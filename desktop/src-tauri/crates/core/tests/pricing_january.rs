mod common;

use common::{batch, evt, temp_storage, ts, with_tokens};
use llm_usage_core::{
    domain::FieldQuality,
    ingest::commit_batch,
    model_names::{offline_model_catalog, reference_model_key_for},
    pricing::{parse_snapshot_json, EstimateOptions, EventEstimate, PricingEvent},
    storage::{pricing::CostSummaryRequest, Storage},
};

const FLASH: &str = "kimi-k3.2-flash";
const SNAPSHOT: &str = "seed-2027-01-01";

#[test]
fn offline_catalogue_preserves_exact_profile_and_documented_limits() {
    let models = offline_model_catalog();
    let mut names = std::collections::BTreeSet::new();
    for model in models {
        assert!(names.insert(&model.id));
        for alias in &model.aliases {
            assert!(names.insert(alias));
            assert_eq!(reference_model_key_for(alias, None, 0), model.id);
        }
        if let Some(limits) = &model.api_limits {
            assert!(limits.source_url.starts_with("https://"));
            assert!(limits.verified_at.parse::<jiff::civil::Date>().is_ok());
            assert!((1..=limits.context_tokens).contains(&limits.max_output_tokens));
            if let Some(default) = limits.default_output_tokens {
                assert!((1..=limits.max_output_tokens).contains(&default));
            }
        }
    }
    for (key, provider) in [
        ("Kimi K3.2 Flash", None),
        ("k3.2-flash", Some("custom")),
        ("kimi-code/k3.2-flash", None),
        ("kimi-coding/k3.2-flash", None),
        ("moonshotai/kimi-k3.2-flash", None),
        ("custom/k3.2-flash", Some("custom")),
        ("custom/k3.2-flash", Some("github-copilot")),
    ] {
        assert_eq!(reference_model_key_for(key, provider, 0), FLASH);
    }
    for key in ["k3.2", "k3.2-flash-256k", "k3.2-pro", "unknown/k3.2-flash"] {
        assert_eq!(reference_model_key_for(key, Some("custom"), 0), key);
    }
    for (id, context, max, default) in [
        (FLASH, 1_048_576, 1_048_576, Some(131_072)),
        ("gemini-helium", 1_048_576, 1_048_576, Some(65_536)),
        ("gpt-6.3-astra", 1_050_000, 128_000, None),
        ("claude-sonnet-5-6", 1_000_000, 128_000, None),
    ] {
        let model = models.iter().find(|m| m.id == id).unwrap();
        assert!(model.pricing_available);
        let limits = model.api_limits.as_ref().unwrap();
        assert_eq!(limits.context_tokens, context);
        assert_eq!(limits.max_output_tokens, max);
        assert_eq!(limits.default_output_tokens, default);
    }
}

#[test]
fn standard_prices_preserve_dates_currencies_cache_reads_and_write_ttls() {
    let (_dir, storage) = temp_storage("january-prices");
    let now = ts("2027-01-01T00:00:00Z");
    storage.ensure_seed_price_snapshot(now).unwrap();
    let book = storage.load_price_book().unwrap();
    for (key, vendor, day, region, currency, input, read, output, writes) in [
        (
            "k3.2-flash",
            "moonshot",
            30,
            "global",
            "USD",
            30,
            60,
            120,
            [Some(30), Some(60)],
        ),
        (
            FLASH,
            "moonshot",
            30,
            "cn",
            "CNY",
            200,
            400,
            800,
            [Some(200), Some(400)],
        ),
        (
            "stepaudio-3-chat",
            "stepfun-ai",
            18,
            "global",
            "USD",
            50,
            1000,
            350,
            [None, None],
        ),
        (
            "stepaudio-3-chat",
            "stepfun",
            18,
            "cn",
            "CNY",
            270,
            7000,
            2200,
            [None, None],
        ),
    ] {
        let mut options = EstimateOptions::default();
        options
            .provider_channels
            .insert(vendor.into(), (region.into(), "api".into()));
        let mut e = PricingEvent {
            provider_id: Some(vendor.into()),
            model_raw: Some(key.into()),
            occurred_at_ms: ts(&format!("2026-12-{day}T00:00:00Z")) - 1,
            input_uncached: Some(1_000_000),
            input_cache_read: Some(1_000_000),
            input_cache_write: Some(1_000_000),
            input_total: Some(3_000_000),
            output_total: Some(1_000_000),
            ..Default::default()
        };
        let book = book.for_model(&e);
        assert!(matches!(
            book.estimate_at_time(&e, &options),
            EventEstimate::Unpriced(_)
        ));
        e.occurred_at_ms += 1;
        for (ttl, write) in [(None, None), (Some(5), writes[0]), (Some(60), writes[1])] {
            if let Some(ttl) = ttl {
                options.cache_ttl_minutes.insert(vendor.into(), ttl);
            }
            let EventEstimate::Priced(a) = book.estimate_at_time(&e, &options) else {
                panic!("{key}/{region}/{ttl:?}")
            };
            assert!(!a.official_fallback);
            assert!(a.substitute_model.is_none());
            assert_eq!(a.currency, currency);
            assert_eq!(a.input_amount_minor, Some(input));
            assert_eq!(a.output_amount_minor, Some(output));
            assert_eq!(a.cache_write_amount_minor, write);
            assert_eq!(
                a.priced_tokens,
                if write.is_some() {
                    4_000_000
                } else {
                    3_000_000
                }
            );
            let row = book
                .rows
                .iter()
                .find(|r| r.price_id == a.matched_price_ids[0])
                .unwrap();
            assert_eq!(row.snapshot_id, SNAPSHOT);
            assert_eq!(row.cache_read_per_mtok_hundredths, Some(read));
            assert_eq!(row.context_threshold_tokens, 0);
            assert!(row.cache_storage_per_mtok_hour_hundredths.is_none());
        }
    }
}

#[test]
fn upgrade_prices_small_cache_hits_once_and_keeps_history_and_raw_model() {
    let (dir, storage) = temp_storage("flash-upgrade");
    let now = ts("2027-01-01T00:00:00Z");
    let old = parse_snapshot_json(include_str!("../prices/seed-2026-12-26.json")).unwrap();
    storage.import_price_snapshot(&old, now).unwrap();
    let events = (0..10)
        .map(|i| {
            let mut e = with_tokens(
                evt("source", &i.to_string(), ts("2026-12-26T10:00:00Z")),
                100_000,
                0,
            );
            e.model_raw = Some("k3.2-flash".into());
            e.provider_id = Some("kimi-code".into());
            e.usage.input_uncached = Some(0);
            e.usage.input_cache_read = Some(100_000);
            e.usage.input_cache_write = Some(0);
            e.quality.input_uncached = FieldQuality::Reported;
            e.quality.input_cache_read = FieldQuality::Reported;
            e.quality.input_cache_write = FieldQuality::Reported;
            e
        })
        .collect();
    commit_batch(&storage, &batch("source", "UTC", now, events), None).unwrap();
    let q = CostSummaryRequest {
        timezone: "UTC".into(),
        first_day: "2026-12-26".into(),
        last_day: "2026-12-26".into(),
        now_ms: now,
        options: EstimateOptions::default(),
        filters: Default::default(),
    };
    storage
        .recompute_unsealed_cost_days("UTC", now, &q.options)
        .unwrap();
    let before = storage.cost_summary(&q).unwrap();
    assert_eq!(before.current_sim.unpriced_reasons["no_price_row"], 10);
    assert!(before.models[0].unit_prices.is_empty());
    assert!(before.models[0].api_limits.is_none());
    drop(storage);
    let storage = Storage::open(&dir.db_path()).unwrap();
    storage.ensure_seed_price_snapshot(now).unwrap();
    storage.ensure_seed_price_snapshot(now + 1).unwrap();
    let snapshots = storage.list_price_snapshots().unwrap();
    assert_eq!(
        snapshots
            .iter()
            .filter(|s| s.snapshot_id == SNAPSHOT)
            .map(|s| s.row_count)
            .collect::<Vec<_>>(),
        [4]
    );
    for archived in [false, true] {
        if archived {
            storage
                .conn()
                .execute_batch("UPDATE daily_usage SET sealed=1; DELETE FROM usage_events;")
                .unwrap();
        }
        let after = storage.cost_summary(&q).unwrap();
        assert_eq!(
            serde_json::to_value(&after.at_time).unwrap(),
            serde_json::to_value(&before.at_time).unwrap()
        );
        assert_eq!(after.current_sim.rows[0].total_amount_minor, 1);
        assert_eq!(after.current_sim.rows[0].priced_tokens, 1_000_000);
        assert_eq!(after.current_sim.rows[0].fallback_event_count, 10);
        let model = &after.models[0];
        assert_eq!(model.model, "k3.2-flash");
        assert_eq!(model.provider, "kimi-code");
        assert_eq!(model.reference_models, [FLASH]);
        assert_eq!(
            model.unit_prices[0].cache_read_per_mtok_hundredths,
            Some(60)
        );
        assert_eq!(model.api_limits.unwrap().context_tokens, 1_048_576);
    }
}
