mod common;
use common::*;
use llm_usage_core::{
    ingest::commit_batch, model_names::*, pricing::*, storage::pricing::CostSummaryRequest,
};

const DATE: &str = "2026-11-16T12:00:00Z";
fn event(model: &str) -> PricingEvent {
    PricingEvent {
        model_raw: Some(model.into()),
        occurred_at_ms: ts(DATE),
        input_uncached: Some(1_000_000),
        input_total: Some(1_000_000),
        output_total: Some(1_000_000),
        ..Default::default()
    }
}

#[test]
fn december_26_seed_preserves_launch_dates_cache_rates_and_promotion_gap() {
    let (_dir, storage) = temp_storage("december-26");
    let now = ts("2026-12-26T00:00:00Z");
    storage.ensure_seed_price_snapshot(now).unwrap();
    storage.ensure_seed_price_snapshot(now + 1).unwrap();
    let book = storage.load_price_book().unwrap();
    assert_eq!(
        book.rows
            .iter()
            .filter(|row| row.snapshot_id == "seed-2026-12-26")
            .count(),
        9
    );
    let opts = EstimateOptions::default();
    for (model, day, total) in [
        ("claude-opus-5.6", 21, 242_000),
        ("claude-sonnet-5-6", 21, 121_000),
        ("gemini-helium", 18, 90_750),
        ("mistral-5-0-nano", 17, 4_175),
        ("mistral-5-0-flash", 17, 8_350),
        ("subq-savant-1.5", 21, 3_050),
    ] {
        let mut e = event(model);
        e.input_uncached = Some(100_000_000);
        e.input_cache_read = Some(100_000_000);
        e.input_total = Some(200_000_000);
        e.output_total = Some(100_000_000);
        e.occurred_at_ms = ts(&format!("2026-12-{day}T00:00:00Z")) - 1;
        assert_eq!(
            book.estimate_at_time(&e, &opts),
            EventEstimate::Unpriced(UnpricedReason::NoPriceRow)
        );
        e.occurred_at_ms += 1;
        let EventEstimate::Priced(rate) = book.estimate_at_time(&e, &opts) else {
            panic!("{model}")
        };
        assert_eq!(rate.currency, "USD");
        assert_eq!(rate.total_amount_minor, total, "{model}");
        assert!(rate.substitute_model.is_none());
    }
    let mut e = event("gpt-6.2-cyber");
    e.occurred_at_ms = now;
    e.input_uncached = Some(0);
    for (input, expected) in [(272_000, 20_054), (272_001, 30_109)] {
        e.input_total = Some(input);
        e.input_cache_read = Some(input);
        let EventEstimate::Priced(rate) = book.estimate_at_time(&e, &opts) else {
            panic!("context tier")
        };
        assert_eq!(rate.total_amount_minor, expected);
    }
    let mut e = event("subq-savant-1.5");
    e.occurred_at_ms = ts("2026-12-28T00:00:00Z");
    assert_eq!(
        book.estimate_at_time(&e, &opts),
        EventEstimate::Unpriced(UnpricedReason::NoPriceRow)
    );
    e.occurred_at_ms = ts("2026-12-29T00:00:00Z");
    let EventEstimate::Priced(rate) = book.estimate_at_time(&e, &opts) else {
        panic!("regular price")
    };
    assert_eq!(rate.total_amount_minor, 60);
    for id in [
        "kimi-k3.2-flash",
        "hy4.1-flash",
        "gpt-live-1.2",
        "stepaudio-3-chat",
        "meta-models/Muse-Glimmer-1.5-30B",
        "inclusionAI/Ling-3.3-flash",
        "PrimeIntellect/INTELLECT-4",
    ] {
        let entry = offline_model_catalog().iter().find(|m| m.id == id).unwrap();
        assert!(!entry.pricing_available);
        let mut e = event(id);
        e.provider_id = Some(entry.provider_id.clone());
        e.occurred_at_ms = now;
        let mut explicit = EstimateOptions::default();
        explicit
            .provider_channels
            .insert(entry.provider_id.clone(), ("global".into(), "api".into()));
        assert_eq!(
            book.estimate_at_time(&e, &explicit),
            EventEstimate::Unpriced(UnpricedReason::NoPriceRow),
            "{id}"
        );
    }
}

#[test]
fn december_highspeed_rates_follow_region_and_start_date() {
    let (_dir, storage) = temp_storage("minimax-highspeed");
    let now = ts("2026-12-17T00:00:00Z");
    for stamp in [now, now + 1] {
        storage.ensure_seed_price_snapshot(stamp).unwrap();
    }
    let book = storage.load_price_book().unwrap();
    let mut e = event("MiniMax-M4-Highspeed");
    e.provider_id = Some("minimax".into());
    e.input_cache_read = Some(1_000_000);
    e.input_total = Some(2_000_000);
    for (region, currency, total, cache) in [("global", "USD", 790, 10), ("cn", "CNY", 5060, 60)] {
        let mut options = EstimateOptions::default();
        options
            .provider_channels
            .insert("minimax".into(), (region.into(), "api".into()));
        e.occurred_at_ms = ts("2026-12-13T23:59:59Z");
        assert_eq!(
            book.estimate_at_time(&e, &options),
            EventEstimate::Unpriced(UnpricedReason::NoPriceRow)
        );
        e.occurred_at_ms += 1000;
        let EventEstimate::Priced(rate) = book.estimate_at_time(&e, &options) else {
            panic!("missing MiniMax-M4-Highspeed rate for {region}");
        };
        assert_eq!(
            (
                rate.currency.as_str(),
                rate.total_amount_minor,
                rate.cache_read_amount_minor
            ),
            (currency, total, Some(cache))
        );
    }
    for model in [
        "deepseek-flash",
        "deepseek-v4-flash",
        "deepseek-v4-flash-vision-exp",
        "deepseek-v4.1-flash-1214",
    ] {
        assert!(offline_model_catalog()
            .iter()
            .any(|m| m.id == model && !m.pricing_available));
        assert_eq!(reference_model_key_at(model, now), model);
        let mut e = event(model);
        e.occurred_at_ms = now;
        assert_eq!(
            book.estimate_at_time(&e, &EstimateOptions::default()),
            EventEstimate::Unpriced(UnpricedReason::NoPriceRow)
        );
    }
}

#[test]
fn december_astra_and_ember_respect_identity_date_and_context() {
    let (_dir, storage) = temp_storage("december-astra");
    let now = ts("2026-12-12T12:00:00Z");
    storage.ensure_seed_price_snapshot(now).unwrap();
    storage.ensure_seed_price_snapshot(now + 1).unwrap();
    let book = storage.load_price_book().unwrap();
    let opts = EstimateOptions::default();
    let model = "gpt-6.3-astra";
    assert!(offline_model_catalog()
        .iter()
        .any(|m| m.id == model && m.pricing_available));
    let mut e = event(model);
    e.occurred_at_ms = ts("2026-12-10T23:59:59Z");
    assert_eq!(
        book.estimate_at_time(&e, &opts),
        EventEstimate::Unpriced(UnpricedReason::NoPriceRow)
    );
    e.occurred_at_ms += 1_000;
    for (tokens, amount) in [(272_000, 4218), (272_001, 6435)] {
        e.input_uncached = Some(tokens);
        e.input_total = Some(tokens);
        let EventEstimate::Priced(result) = book.estimate_at_time(&e, &opts) else {
            panic!("Astra tier")
        };
        assert_eq!(
            (result.currency.as_str(), result.total_amount_minor),
            ("USD", amount)
        );
        assert!(result.substitute_model.is_none());
    }
    e.input_uncached = Some(0);
    e.input_cache_read = Some(1_000_000);
    e.input_total = Some(1_000_000);
    let EventEstimate::Priced(result) = book.estimate_at_time(&e, &opts) else {
        panic!("Astra cache read")
    };
    assert_eq!(result.cache_read_amount_minor, Some(80));
    for id in [
        "gpt-6.3-astra-healthcare",
        "gpt-6.1-terra-healthcare",
        "gpt-6-luna-healthcare",
    ] {
        assert!(offline_model_catalog()
            .iter()
            .any(|m| m.id == id && !m.pricing_available));
        e.model_raw = Some(id.into());
        assert!(matches!(
            book.for_model(&e).estimate(&e, &opts, now),
            EventEstimate::Unpriced(_)
        ));
    }
    let mut ember = event("muse-ember-1.1");
    for (date, expected) in [
        ("2026-12-14T12:00:00Z", Some(0)),
        ("2026-12-15T12:00:00Z", None),
        ("2026-12-16T12:00:00Z", Some(42)),
    ] {
        ember.occurred_at_ms = ts(date);
        let price = match book.estimate_at_time(&ember, &opts) {
            EventEstimate::Priced(r) => Some(r.total_amount_minor),
            EventEstimate::Unpriced(_) => None,
        };
        assert_eq!(price, expected);
    }
}

#[test]
fn november_offline_prices_and_future_intervals_preserve_model_identity() {
    let (_dir, storage) = temp_storage("nov-prices");
    storage.ensure_seed_price_snapshot(ts(DATE)).unwrap();
    let book = storage.load_price_book().unwrap();
    for (model, currency, amount) in [
        ("gpt-6.1-terra", "USD", 950),
        ("claude-fable-5-2", "USD", 4800),
        ("gemini-4-carbon", "USD", 1200),
        ("gemini-4-hydrogen", "USD", 900),
        ("qwen4-max", "CNY", 4000),
        ("qwen3.8-max", "CNY", 4800),
        ("qwen3.8-flash", "CNY", 350),
    ] {
        let e = event(model);
        let EventEstimate::Priced(result) =
            book.for_model(&e)
                .estimate(&e, &EstimateOptions::default(), ts(DATE))
        else {
            panic!("missing {model}")
        };
        assert_eq!(
            (result.currency.as_str(), result.total_amount_minor),
            (currency, amount),
            "{model}"
        );
        assert_eq!(e.model_raw.as_deref(), Some(model));
    }
    let e = event("gemini-4-carbon");
    for (date, amount) in [
        ("2026-11-30T23:59:59Z", 1200),
        ("2026-12-01T00:00:00Z", 2400),
    ] {
        let EventEstimate::Priced(r) =
            book.for_model(&e)
                .estimate(&e, &EstimateOptions::default(), ts(date))
        else {
            panic!("dated rate")
        };
        assert_eq!(r.total_amount_minor, amount);
    }
}
#[test]
fn preview_alias_is_known_without_inventing_a_price_or_aliasing_a_routing_key() {
    let models = offline_model_catalog();
    let preview = models.iter().find(|m| m.id == "qwen4-max-preview").unwrap();
    assert!(!preview.pricing_available);
    assert!(!preview.source_urls.is_empty());
    assert_eq!(
        reference_model_key("alibaba/qwen4.0-max-preview"),
        "qwen4-max-preview"
    );
    assert_eq!(reference_model_key("qmodel_latest"), "qmodel-latest");
    let (_dir, storage) = temp_storage("preview-price");
    storage.ensure_seed_price_snapshot(ts(DATE)).unwrap();
    let book = storage.load_price_book().unwrap();
    for model in ["qwen4-max-preview", "qwen4.0-max-preview"] {
        let e = event(model);
        let EventEstimate::Priced(amount) =
            book.for_model(&e)
                .estimate(&e, &EstimateOptions::default(), ts(DATE))
        else {
            panic!("{model}")
        };
        assert_eq!(amount.substitute_model.as_deref(), Some("qwen4-max"));
        assert_eq!(
            (amount.currency.as_str(), amount.total_amount_minor),
            ("CNY", 4000)
        );
        assert_eq!(
            book.estimate_at_time(&e, &EstimateOptions::default()),
            EventEstimate::Unpriced(UnpricedReason::NoPriceRow)
        );
    }
    for model in ["qwen4-max-unknown", "qmodel_latest"] {
        let e = event(model);
        assert!(
            matches!(
                book.for_model(&e)
                    .estimate(&e, &EstimateOptions::default(), ts(DATE)),
                EventEstimate::Unpriced(_)
            ),
            "{model}"
        );
    }
}

#[test]
fn december_catalogue_preserves_exact_routing_ids_and_price_dates() {
    let models = offline_model_catalog();
    assert_eq!(reference_model_key("mistral-multimodal-embed"), "clipstral");
    assert_eq!(reference_model_key("openai/chat-latest"), "chat-latest");
    assert_eq!(official_providers("chat-latest"), &["openai"]);
    for id in [
        "gpt-6.2-astra-healthcare",
        "gpt-6.2-sol-healthcare",
        "gpt-6-astra-healthcare",
        "gpt-6.1-sol-healthcare",
        "clipstral",
    ] {
        assert!(models.iter().any(|m| m.id == id && !m.pricing_available));
    }
    for id in ["glm-5.4", "minimax-m4", "qwen4-35b-a3b"] {
        assert!(models.iter().any(|m| m.id == id && m.pricing_available));
    }
    assert_eq!(official_providers("minimax-m4"), &["minimax", "minimax-cn"]);

    let (_dir, storage) = temp_storage("december-model-cache");
    let now = ts("2026-12-02T12:00:00Z");
    storage.ensure_seed_price_snapshot(now).unwrap();
    storage.ensure_seed_price_snapshot(now + 1).unwrap();
    let snapshots = storage.list_price_snapshots().unwrap();
    let december: Vec<_> = snapshots
        .iter()
        .filter(|s| s.snapshot_id == "seed-2026-12-02")
        .map(|s| s.row_count)
        .collect();
    assert_eq!(december, [1]);
    let book = storage.load_price_book().unwrap();
    let mut request = event("chat-latest");
    let effective_at = ts("2026-11-24T00:00:00Z");
    request.occurred_at_ms = effective_at - 1;
    assert_eq!(
        book.estimate_at_time(&request, &EstimateOptions::default()),
        EventEstimate::Unpriced(UnpricedReason::NoPriceRow)
    );
    request.occurred_at_ms = effective_at;
    let EventEstimate::Priced(result) =
        book.estimate_at_time(&request, &EstimateOptions::default())
    else {
        panic!("missing the chat-latest standard rate");
    };
    assert_eq!(
        (result.currency.as_str(), result.total_amount_minor),
        ("USD", 3500)
    );
}

#[test]
fn november_23_catalogue_keeps_glm_plan_unpriced_and_applies_official_api_tiers() {
    let glm = offline_model_catalog()
        .iter()
        .find(|m| m.id == "glm-5.4")
        .unwrap();
    assert!(glm.pricing_available);
    let (_dir, storage) = temp_storage("nov-23-prices");
    let now = ts("2026-11-23T12:00:00Z");
    storage.ensure_seed_price_snapshot(now).unwrap();
    storage.ensure_seed_price_snapshot(now + 1).unwrap();
    let book = storage.load_price_book().unwrap();
    let mut glm_event = event("glm-5.4");
    glm_event.occurred_at_ms = now;
    assert_eq!(
        book.estimate_at_time(&glm_event, &EstimateOptions::default()),
        EventEstimate::Unpriced(UnpricedReason::NoPriceRow)
    );
    // GLM-5.4 pay-as-you-go rows start 2026-12-02 on BigModel CN (CNY) and Z.ai Global (USD).
    let dec_now = ts("2026-12-08T12:00:00Z");
    let mut glm_cn = event("glm-5.4");
    glm_cn.occurred_at_ms = ts("2026-12-02T00:00:00Z");
    glm_cn.provider_id = Some("zhipuai".into());
    let mut cn_opts = EstimateOptions::default();
    cn_opts
        .provider_channels
        .insert("zhipuai".into(), ("cn".into(), "bigmodel".into()));
    let EventEstimate::Priced(glm_cn_res) = book.estimate_at_time(&glm_cn, &cn_opts) else {
        panic!("missing GLM-5.4 CN rate on 2026-12-02");
    };
    assert_eq!(
        (glm_cn_res.currency.as_str(), glm_cn_res.total_amount_minor),
        ("CNY", 3600)
    );

    let mut glm_global = event("glm-5.4");
    glm_global.occurred_at_ms = ts("2026-12-02T00:00:00Z");
    glm_global.provider_id = Some("zai".into());
    let mut global_opts = EstimateOptions::default();
    global_opts
        .provider_channels
        .insert("zai".into(), ("global".into(), "zai".into()));
    let EventEstimate::Priced(glm_global_res) = book.estimate_at_time(&glm_global, &global_opts)
    else {
        panic!("missing GLM-5.4 global rate on 2026-12-02");
    };
    assert_eq!(
        (
            glm_global_res.currency.as_str(),
            glm_global_res.total_amount_minor
        ),
        ("USD", 580)
    );

    let mut minimax = event("minimax-m4");
    minimax.occurred_at_ms = ts("2026-12-03T00:00:00Z");
    let EventEstimate::Priced(mm_res) =
        book.for_model(&minimax)
            .estimate(&minimax, &EstimateOptions::default(), dec_now)
    else {
        panic!("missing MiniMax-M4 standard rate");
    };
    assert_eq!(
        (mm_res.currency.as_str(), mm_res.total_amount_minor),
        ("USD", 390)
    );

    let mut qwen35b = event("qwen4-35b-a3b");
    qwen35b.occurred_at_ms = ts("2026-12-04T00:00:00Z");
    let EventEstimate::Priced(qw_res) =
        book.for_model(&qwen35b)
            .estimate(&qwen35b, &EstimateOptions::default(), dec_now)
    else {
        panic!("missing Qwen4-35B-A3B standard rate");
    };
    assert_eq!(
        (qw_res.currency.as_str(), qw_res.total_amount_minor),
        ("CNY", 280)
    );
    for (model, tokens, amount) in [
        ("gemini-4-neon", 1_000_000, 1800),
        ("gpt-6.2-astra", 272_000, 4218),
        ("gpt-6.2-astra", 272_001, 6435),
        ("gpt-6.2-sol", 1_000_000, 1900),
    ] {
        let mut e = event(model);
        e.occurred_at_ms = now;
        e.input_uncached = Some(tokens);
        e.input_total = Some(tokens);
        let EventEstimate::Priced(result) = book.estimate_at_time(&e, &EstimateOptions::default())
        else {
            panic!("missing {model}");
        };
        assert_eq!(result.total_amount_minor, amount, "{model}");
    }
    let mut hy4 = event("hy4-flash");
    hy4.provider_id = Some("tencent".into());
    let mut options = EstimateOptions::default();
    options
        .provider_channels
        .insert("tencent".into(), ("cn-guangzhou".into(), "api".into()));
    for (date, amount) in [("2026-11-29T12:00:00Z", 125), ("2026-12-01T00:00:00Z", 250)] {
        hy4.occurred_at_ms = ts(date);
        let EventEstimate::Priced(result) = book.estimate_at_time(&hy4, &options) else {
            panic!("missing Guangzhou rate on {date}");
        };
        assert_eq!(
            (result.currency.as_str(), result.total_amount_minor),
            ("CNY", amount)
        );
    }
    hy4.occurred_at_ms = ts("2026-11-30T08:00:00Z");
    assert!(matches!(
        book.estimate_at_time(&hy4, &options),
        EventEstimate::Unpriced(_)
    ));
}

#[test]
fn old_database_imports_november_snapshot_once_without_rewriting_estimates() {
    let (dir, storage) = temp_storage("nov-upgrade");
    let old = parse_snapshot_json(include_str!("../prices/seed-2026-10-24.json")).unwrap();
    storage.import_price_snapshot(&old, ts(DATE)).unwrap();
    let mut e = with_tokens(evt("native", "terra", ts(DATE)), 1_000_000, 1_000_000);
    e.model_raw = Some("gpt-6.1-terra".into());
    e.usage.input_uncached = Some(1_000_000);
    e.quality.input_uncached = llm_usage_core::domain::FieldQuality::Reported;
    commit_batch(&storage, &batch("native", "UTC", ts(DATE), vec![e]), None).unwrap();
    let q = CostSummaryRequest {
        timezone: "UTC".into(),
        first_day: "2026-11-16".into(),
        last_day: "2026-11-16".into(),
        now_ms: ts(DATE),
        options: EstimateOptions::default(),
        filters: Default::default(),
    };
    storage
        .recompute_unsealed_cost_days("UTC", ts(DATE), &q.options)
        .unwrap();
    let before = serde_json::to_value(storage.cost_summary(&q).unwrap().at_time).unwrap();
    drop(storage);
    let storage = llm_usage_core::storage::Storage::open(&dir.db_path()).unwrap();
    for now in [ts(DATE), ts(DATE) + 1] {
        storage.ensure_seed_price_snapshot(now).unwrap();
    }
    assert_eq!(
        storage
            .list_price_snapshots()
            .unwrap()
            .iter()
            .filter(|s| s.snapshot_id == "seed-2026-11-16")
            .count(),
        1
    );
    let after = storage.cost_summary(&q).unwrap();
    assert_eq!(serde_json::to_value(after.at_time).unwrap(), before);
    assert_eq!(after.current_sim.rows[0].total_amount_minor, 950);
}
