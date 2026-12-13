//! Parallel collection must retain Codex's validated, non-counting inherited records.
mod common;
use common::*;
use llm_usage_core::{
    adapters::{built_in_adapters, framework::*},
    jobs::{RunStatus, TriggerKind},
    storage::Storage,
};
use serde_json::json;
use std::{
    path::Path,
    sync::{Arc, Mutex},
};

fn sources(dir: &TempDir, malformed: bool) -> std::path::PathBuf {
    let root = dir.path().join(".codex");
    let day_dir = root.join("sessions/2026/10/28");
    std::fs::create_dir_all(&day_dir).unwrap();
    let usage = json!({"input_tokens":100,"cached_input_tokens":80,"cache_write_input_tokens":0,
        "output_tokens":20,"reasoning_output_tokens":5,"total_tokens":120});
    for (index, version) in ["0.164.0-alpha.11.1", "0.165.0-alpha.1.2"]
        .iter()
        .enumerate()
    {
        let rows = [
            json!({"type":"session_meta","payload":{"id":format!("child-{index}"),"cli_version":version}}),
            json!({"timestamp":"2026-10-28T00:00:00Z","type":"compacted","payload":{
                "latest_token_usage_record":{"thread_id":"owner","session_id":"owner","response_id":"native-call","usage":usage}}}),
            json!({"type":"world_state","payload":{"full":true,"state":{}}}),
            json!({"type":"turn_context","payload":{"model":"synthetic-model"}}),
            json!({"timestamp":"2026-10-28T00:00:00Z","type":"event_msg","payload":{
                "type":"token_count","info":{"total_token_usage":usage}}}),
            json!({"type":"event_msg","payload":{"type":"thread_settings_applied"}}),
            json!({"type":"event_msg","payload":{"type":"task_started"}}),
            json!({"type":"event_msg","payload":{"type":"task_complete"}}),
        ];
        let text = rows.iter().map(|v| format!("{v}\n")).collect::<String>();
        std::fs::write(day_dir.join(format!("rollout-child-{index}.jsonl")), text).unwrap();
    }
    if malformed {
        let text = format!(
            "{}\n{}\n",
            json!({"type":"session_meta","payload":{"id":"bad","cli_version":"0.165.0-alpha.1.2"}}),
            json!({"timestamp":"2026-10-28T00:00:00Z","type":"compacted","payload":{
                "latest_token_usage_record":{"thread_id":"owner","response_id":"bad","usage":{"input_tokens":100}}}})
        );
        std::fs::write(day_dir.join("rollout-bad.jsonl"), text).unwrap();
    }
    root
}

fn config(now: i64) -> RunConfig {
    RunConfig {
        timezone: "UTC".into(),
        now_ms: now,
        limits: ScanLimits::default(),
        trigger: TriggerKind::Manual,
        origin_host_id: None,
        run_id_prefix: format!("parallel-compat-{now}"),
    }
}

fn parallel(storage: &Mutex<Storage>, root: &Path, now: i64) -> Vec<SourceRunReport> {
    let adapters = built_in_adapters();
    let requests = adapters
        .iter()
        .map(|adapter| ParallelScanRequest {
            adapter: adapter.as_ref(),
            context: DiscoverContext {
                home_dir: Some(root.parent().unwrap().into()),
                ..Default::default()
            },
            config: RunConfig {
                run_id_prefix: format!("parallel-compat-{now}-{}", adapter.adapter_id()),
                ..config(now)
            },
            filter: InstanceFilter::default(),
        })
        .collect::<Vec<_>>();
    run_adapter_scans_parallel(storage, &requests, None, Arc::new(|| true), None)
        .into_iter()
        .flat_map(|result| result.unwrap())
        .collect()
}

fn count(storage: &Storage, sql: &str) -> i64 {
    storage.conn().query_row(sql, [], |row| row.get(0)).unwrap()
}

#[test]
fn parallel_registry_accepts_inherited_only_files_without_counting_tokens() {
    let dir = TempDir::new("codex-parallel-inherited");
    let root = sources(&dir, true);
    let (_db, storage) = temp_storage("codex-parallel-inherited");
    let storage = Mutex::new(storage);
    let reports = parallel(&storage, &root, 1000);
    assert!(
        reports.iter().all(|r| r.finish == RunStatus::Succeeded),
        "reports: {reports:?}"
    );
    assert_eq!(
        reports
            .iter()
            .filter(|r| r.instance_id.starts_with("codex@"))
            .count(),
        1
    );
    let storage = storage.lock().unwrap();
    assert_eq!(
        count(
            &storage,
            "SELECT COUNT(*) FROM source_files WHERE status='active_compat'"
        ),
        2,
        "reports: {reports:?}"
    );
    assert_eq!(
        count(
            &storage,
            "SELECT COUNT(*) FROM source_files WHERE status='incompatible'"
        ),
        1
    );
    assert_eq!(count(&storage, "SELECT COUNT(*) FROM usage_events"), 0);
    assert_eq!(
        summary(&storage, "2026-10-28", "2026-10-28")
            .totals
            .total_tokens_known,
        None
    );
    assert_eq!(
        count(
            &storage,
            "SELECT COUNT(*) FROM diagnostics WHERE code='inherited_compaction_usage'"
        ),
        2
    );
    assert!(
        count(
            &storage,
            "SELECT COUNT(*) FROM diagnostics WHERE code='usage_shape_deviation'"
        ) > 0
    );
}

fn recover_unchanged_incompatible_files(fail_commit: bool) {
    let dir = TempDir::new("codex-parallel-old-state");
    let root = sources(&dir, false);
    let db = TempDir::new("codex-parallel-old-state-db");
    let history;
    {
        let storage = Storage::open(&db.db_path()).unwrap();
        let ctx = DiscoverContext {
            manual_roots: vec![root.clone()],
            ..Default::default()
        };
        run_adapter_scan(
            &storage,
            &llm_usage_core::adapters::codex::CodexAdapter,
            &ctx,
            &config(1000),
        )
        .unwrap();
        // The old parallel wrapper rejected these files without persisting their cursors.
        storage.conn().execute_batch("UPDATE source_files SET status='incompatible'; DELETE FROM ingestion_checkpoints;
            INSERT INTO diagnostics(code,message,created_ms) VALUES ('prior_diagnostic','retained',1);").unwrap();
        history = count(&storage, "SELECT COUNT(*) FROM diagnostics");
    }
    let storage = Mutex::new(Storage::open(&db.db_path()).unwrap());
    if fail_commit {
        storage.lock().unwrap().conn().execute_batch("CREATE TRIGGER reject_compat BEFORE INSERT ON ingestion_checkpoints BEGIN SELECT RAISE(ABORT,'synthetic compatibility failure'); END;").unwrap();
        let reports = parallel(&storage, &root, 2000);
        assert_eq!(reports[0].finish, RunStatus::Failed);
        let s = storage.lock().unwrap();
        assert_eq!(count(&s,"SELECT COUNT(*) FROM source_files WHERE status='incompatible' AND last_seen_ms=1000"), 2);
        assert_eq!(count(&s, "SELECT COUNT(*) FROM diagnostics"), history);
        assert_eq!(count(&s, "SELECT COUNT(*) FROM ingestion_checkpoints"), 0);
        s.conn()
            .execute_batch("DROP TRIGGER reject_compat")
            .unwrap();
    }
    let reports = parallel(&storage, &root, 3000);
    assert_eq!(reports[0].finish, RunStatus::Succeeded);
    {
        let s = storage.lock().unwrap();
        assert_eq!(
            count(
                &s,
                "SELECT COUNT(*) FROM source_files WHERE status='incompatible'"
            ),
            0
        );
        assert_eq!(count(&s,"SELECT COUNT(*) FROM source_files WHERE status='active_compat' AND first_seen_ms=1000"), 2);
        assert_eq!(count(&s, "SELECT COUNT(*) FROM usage_events"), 0);
        assert_eq!(
            count(
                &s,
                "SELECT COUNT(*) FROM diagnostics WHERE code='prior_diagnostic'"
            ),
            1
        );
        assert!(count(&s, "SELECT COUNT(*) FROM diagnostics") >= history);
        assert_eq!(count(&s,"SELECT COUNT(*) FROM ingestion_checkpoints WHERE json_extract(cursor_value,'$.offset')>0"), 2);
    }
    let repeated = parallel(&storage, &root, 4000);
    assert!(repeated[0].files.iter().all(|f| f.status == "unchanged"));
    assert_eq!(
        count(
            &storage.lock().unwrap(),
            "SELECT COUNT(*) FROM usage_events"
        ),
        0
    );
}

#[test]
fn parallel_registry_recovers_unchanged_incompatible_files_after_reopen() {
    recover_unchanged_incompatible_files(false);
}

#[test]
fn parallel_compatibility_recovery_rolls_back_and_retains_diagnostic_history() {
    recover_unchanged_incompatible_files(true);
}

fn fork_records(version: &str) -> serde_json::Value {
    json!([
        {"ordinal":0,"type":"session_meta","payload":{
            "cli_version":version,"id":"child","session_id":"root","history_mode":"paginated",
            "parent_thread_id":"parent","forked_from_id":"parent","subagent_history_start_ordinal":3,
            "source":{"subagent":{"thread_spawn":{"parent_thread_id":"parent","depth":2}}}}},
        {"ordinal":1,"type":"session_meta","payload":{
            "cli_version":version,"id":"parent","session_id":"root","history_mode":"paginated",
            "history_base":{"thread_id":"parent","end_ordinal_exclusive":15,"end_byte_offset":1024}}},
        {"ordinal":2,"type":"compacted","payload":{"latest_token_usage_record":null}},
        {"ordinal":3,"type":"event_msg","payload":{"type":"task_started"}},
        {"ordinal":4,"type":"inter_agent_communication_metadata","payload":{"trigger_turn":true}},
        {"ordinal":5,"type":"event_msg","payload":{"type":"token_count","info":null}},
        {"ordinal":6,"type":"event_msg","payload":{"type":"turn_aborted"}},
    ])
}

fn fork_lines(rows: &serde_json::Value) -> String {
    rows.as_array()
        .unwrap()
        .iter()
        .map(|row| format!("{row}\n"))
        .collect()
}

#[test]
fn aborted_paginated_forks_recover_without_usage_or_losing_diagnostics() {
    let dir = TempDir::new("codex-aborted-forks");
    let root = dir.path().join(".codex");
    let sessions = root.join("sessions");
    std::fs::create_dir_all(&sessions).unwrap();
    for (index, version) in ["0.177.3", "0.199.0-alpha.1"].into_iter().enumerate() {
        let mut rows = fork_records(version);
        rows[0]["payload"]["id"] = json!(format!("child-{index}"));
        std::fs::write(
            sessions.join(format!("rollout-{index}.jsonl")),
            fork_lines(&rows),
        )
        .unwrap();
    }
    let db = TempDir::new("codex-aborted-forks-db");
    {
        let storage = Mutex::new(Storage::open(&db.db_path()).unwrap());
        let first = parallel(&storage, &root, 1000);
        assert_eq!(first[0].files.len(), 2);
        for file in &first[0].files {
            assert_eq!(file.status, "complete");
            assert_eq!((file.events, file.diagnostics), (0, 0));
        }
        storage
            .lock()
            .unwrap()
            .conn()
            .execute_batch(
                "UPDATE source_instances SET parser_version='codex-rollout-10';
                 UPDATE source_files SET status='incompatible';
                 DELETE FROM ingestion_checkpoints;
                 INSERT INTO diagnostics(code,message,created_ms) VALUES
                 ('unexpected_session_meta','old header',1),('unknown_record_type','old metadata',1);",
            )
            .unwrap();
    }
    let storage = Mutex::new(Storage::open(&db.db_path()).unwrap());
    let replay = parallel(&storage, &root, 2000);
    assert!(replay[0]
        .files
        .iter()
        .all(|f| f.status == "complete" && f.diagnostics == 0));
    {
        let s = storage.lock().unwrap();
        assert_eq!(count(&s, "SELECT COUNT(*) FROM source_files WHERE status='active_compat' AND first_seen_ms=1000"), 2);
        assert_eq!(count(&s, "SELECT COUNT(*) FROM ingestion_checkpoints WHERE json_extract(cursor_value,'$.offset')>0"), 2);
        assert_eq!(count(&s, "SELECT COUNT(*) FROM diagnostics WHERE code IN ('unexpected_session_meta','unknown_record_type')"), 2);
        assert_eq!(count(&s, "SELECT COUNT(*) FROM usage_events"), 0);
        assert_eq!(count(&s, "SELECT COUNT(*) FROM source_aggregates"), 0);
    }
    assert!(parallel(&storage, &root, 3000)[0]
        .files
        .iter()
        .all(|f| f.status == "unchanged"));
}

#[test]
fn inherited_header_across_windows_preserves_child_and_does_not_supply_history_base() {
    let dir = TempDir::new("codex-fork-window");
    let rows = fork_records("0.177.3");
    let root = codex_root_with_file(&dir, "rollout-window.jsonl", fork_lines(&rows).as_bytes());
    let (_db, storage) = temp_storage("codex-fork-window");
    let now = ts("2026-12-13T00:02:00Z");
    let mut limits = ScanLimits::default();
    limits.jsonl.max_lines = Some(1);
    run_codex_with_limits(&storage, &root, now, limits);
    let resumed = run_codex(&storage, &root, now + 1);
    assert_eq!(resumed[0].files[0].lines_read, 6);
    assert_eq!(resumed[0].files[0].diagnostics, 0);
    assert_eq!(count(&storage, "SELECT COUNT(*) FROM ingestion_checkpoints WHERE json_extract(parse_context,'$.has_history_base')=0"), 1);
    let path = root.join("sessions/2026/09/24/rollout-window.jsonl");
    let call = json!({"type":"token_usage_record","timestamp":"2026-12-13T00:01:00Z",
        "payload":{"thread_id":"child","session_id":"root","response_id":"own","usage":{
            "input_tokens":100,"cached_input_tokens":50,"cache_write_input_tokens":0,
            "output_tokens":20,"reasoning_output_tokens":5,"total_tokens":120}}});
    use std::io::Write;
    writeln!(
        std::fs::OpenOptions::new().append(true).open(path).unwrap(),
        "{call}"
    )
    .unwrap();
    let appended = run_codex(&storage, &root, now + 2);
    assert_eq!(appended[0].files[0].events, 1);
    assert_eq!(appended[0].outcome.as_ref().unwrap().added, 1);
    assert_eq!(
        run_codex(&storage, &root, now + 3)[0].files[0].status,
        "unchanged"
    );
    let own_call = "SELECT COUNT(*) FROM usage_events
        WHERE session_id='child' AND parent_session_id='parent' AND call_category='sub_agent'
        AND total_tokens=120 AND schema_version='0.177.3' AND parse_basis='latest_fallback'";
    assert_eq!(count(&storage, own_call), 1);
}

#[test]
fn unrelated_headers_and_changed_control_shapes_still_fail_compatibility() {
    let header = "unexpected_session_meta";
    let control = "unknown_record_type";
    for (path, value, code) in [
        ("/0/payload/cli_version", json!(null), header),
        ("/0/payload/forked_from_id", json!("other"), header),
        (
            "/0/payload/subagent_history_start_ordinal",
            json!(1),
            header,
        ),
        (
            "/0/payload/source/subagent/thread_spawn/parent_thread_id",
            json!("other"),
            header,
        ),
        ("/1/payload/id", json!("other"), header),
        ("/1/payload/session_id", json!("other"), header),
        ("/1/payload/cli_version", json!("0.177.1"), header),
        ("/1/ordinal", json!(3), header),
        ("/4/payload", json!({"trigger_turn":1}), control),
        (
            "/4/payload",
            json!({"trigger_turn":true,"usage":{}}),
            control,
        ),
        ("/5/payload/info", json!({}), "usage_shape_deviation"),
    ] {
        let mut rows = fork_records("0.177.3");
        *rows.pointer_mut(path).unwrap() = value;
        let dir = TempDir::new("codex-fork-invalid");
        let root =
            codex_root_with_file(&dir, "rollout-invalid.jsonl", fork_lines(&rows).as_bytes());
        let (_db, storage) = temp_storage("codex-fork-invalid");
        let first = run_codex(&storage, &root, 1000);
        let file = &first[0].files[0];
        assert_eq!(file.status, "incompatible", "{path}");
        assert_eq!(file.diagnostics, 1, "{path}");
        assert_eq!(
            count(&storage, "SELECT COUNT(*) FROM ingestion_checkpoints"),
            0
        );
        let found: i64 = storage
            .conn()
            .query_row(
                "SELECT COUNT(*) FROM diagnostics WHERE code=?1",
                [code],
                |r| r.get(0),
            )
            .unwrap();
        assert_eq!(found, 1, "{path}");
    }
}
