use ripwire_rs::gate::baseline::{
    QualitySnapshot, compute_snapshot, parse_snapshot_from_str, serialize_snapshot_to_string,
};
use ripwire_rs::gate::quality_delta::{
    DeltaCliOptions, MemberStatus, NumericSeverity, QualityDeltaFacts, QualityRegression, StaleAck,
    ack_matching_regressions, apply_cli_delta_options_with_writer, assemble_quality_delta_report,
    body_text_kinds, classify_numeric, collect_changed_clone_regressions, compute_quality_delta,
    compute_quality_delta_with_acks, content_id, is_changed_callable, parse_acks_content,
    resolve_delta_head_sha, split_ack_patterns, stale_replay_for, symbol_matches_and_changed,
};
use ripwire_rs::metrics::source_mask::mask_source;
use ripwire_rs::query::commands::QueryContext;
use ripwire_rs::query::safety::{SafetyContext, baseline_from_facts};
use ripwire_rs::{
    CloneGroup, CloneIdiom, CloneType, FileInfo, Graph, IngestResult, Interner, Lang, SymKind,
    Symbol, ToXmlString,
};

fn setup_baseline_repository(interner: &Interner) -> (IngestResult, Graph) {
    let mut ingest = IngestResult::new();

    let p = interner.intern("src/calc.rs");
    ingest.files.push(FileInfo {
        id: 0,
        path: p,
        lang: Lang::Rust,
        line_count: 50,
        byte_size: 1000,
    });

    let s_name = interner.intern("evaluate");
    let mut sym = Symbol::new(0, s_name, s_name, SymKind::Function, Lang::Rust, 0, 10);
    sym.ccx = 10;
    sym.loc = 25;
    sym.max_nest = 2;
    sym.params = 2;

    ingest.symbols.push(sym);
    let graph = Graph::build(&ingest, interner);
    (ingest, graph)
}

#[test]
fn test_snapshot_computation_and_serialization() {
    let interner = Interner::new();
    let (ingest, graph) = setup_baseline_repository(&interner);

    let snap = compute_snapshot(&ingest, &graph, &interner, "test_sha_123");
    assert_eq!(snap.head_sha, "test_sha_123");
    assert_eq!(snap.ccx_by_sym["src/calc.rs::evaluate"], 10);
    assert_eq!(snap.loc_by_sym["src/calc.rs::evaluate"], 25);
    assert_eq!(snap.nest_by_sym["src/calc.rs::evaluate"], 2);
    assert_eq!(snap.params_by_sym["src/calc.rs::evaluate"], 2);

    let serialized = serialize_snapshot_to_string(&snap);
    assert!(serialized.contains("head test_sha_123"));
    assert!(serialized.contains("ccx src/calc.rs::evaluate 10"));

    let deserialized = parse_snapshot_from_str(&serialized);
    assert_eq!(deserialized.head_sha, snap.head_sha);
    assert_eq!(deserialized.ccx_by_sym, snap.ccx_by_sym);
}

#[test]
fn test_quality_delta_clean_vs_regression() {
    let mut baseline = QualitySnapshot {
        head_sha: "sha_base".to_string(),
        ..Default::default()
    };
    baseline
        .ccx_by_sym
        .insert("src/calc.rs::evaluate".to_string(), 10);
    baseline
        .loc_by_sym
        .insert("src/calc.rs::evaluate".to_string(), 25);

    let mut clean_working = baseline.clone();
    let clean_report = compute_quality_delta(&clean_working, &baseline, "test-base");
    assert_eq!(clean_report.regressions.len(), 0);
    assert_eq!(clean_report.gating_count, 0);
    assert!(!clean_report.has_gating_failures());

    clean_working
        .ccx_by_sym
        .insert("src/calc.rs::evaluate".to_string(), 25);
    clean_working
        .line_by_sym
        .insert("src/calc.rs::evaluate".to_string(), 7);
    let reg_report = compute_quality_delta(&clean_working, &baseline, "test-base");
    assert_eq!(reg_report.regressions.len(), 1);
    assert_eq!(reg_report.gating_count, 1);
    assert!(reg_report.has_gating_failures());

    let reg = &reg_report.regressions[0];
    assert_eq!(reg.kind, "complexity");
    assert_eq!(reg.sym_name, "evaluate");
    assert_eq!(reg.was_val, 10);
    assert_eq!(reg.now_val, 25);
    assert!(reg.is_gating);
    assert!(!reg.is_new_symbol);

    let xml = reg_report.to_xml_string();
    assert!(xml.contains("gating=\"1\""));
    assert!(xml.contains("<r kind=\"complexity\" sym=\"evaluate\" was=\"10\" now=\"25\" bar=\"15\" p=\"src/calc.rs:7\" gating=\"1\" next=\"--expand=src/calc.rs:evaluate\"/>"));
}

#[test]
fn test_quality_delta_new_symbol_and_dead_code() {
    let baseline = QualitySnapshot::default();
    let mut working = QualitySnapshot::default();

    working
        .ccx_by_sym
        .insert("src/new.rs::monster".to_string(), 35);
    working
        .dead_symbols
        .insert("src/new.rs::monster".to_string());

    let report = compute_quality_delta(&working, &baseline, "head");
    assert_eq!(report.new_symbol_count, 2);
    assert_eq!(report.gating_count, 0);
    assert!(!report.has_gating_failures());

    let xml = report.to_xml_string();
    assert!(xml.contains("origin=\"new-symbol\""));
}

#[test]
fn test_quality_baseline_rejects_absorbing_findings_unless_allowed() {
    let interner = Interner::new();
    let (ingest, graph) = setup_baseline_repository(&interner);
    let state = SafetyContext {
        root: ":memory:",
        ingest: &ingest,
        graph: &graph,
        interner: &interner,
    };
    let absorbed = Some((2, "complexity evaluate src/calc.rs:10 was=5 now=10"));
    let error = baseline_from_facts(&state, "fixture-head", absorbed, false)
        .expect_err("refuse to absorb supplied gating findings");
    assert!(error.to_string().contains("2 gating finding(s)"));
    assert!(error.to_string().contains("--allow-dirty"));

    let snapshot = baseline_from_facts(&state, "fixture-head", absorbed, true).unwrap();
    assert_eq!(snapshot.head_sha, "fixture-head");
    assert!(snapshot.dirty);
    assert_eq!(snapshot.absorbed, 2);
    assert_eq!(snapshot.ccx_by_sym["src/calc.rs::evaluate"], 10);

    let baseline = baseline_from_facts(&state, "fixture-head", None, false).unwrap();
    assert!(!baseline.dirty);
    assert_eq!(baseline.absorbed, 0);
    let mut working = baseline.clone();
    working
        .ccx_by_sym
        .insert("src/calc.rs::evaluate".to_string(), 25);
    let report = compute_quality_delta(&working, &baseline, "fixture-head");
    assert!(report.has_gating_failures());
    assert_eq!(report.gating_count, 1);
    assert!(report.to_xml_string().contains(
        "<r kind=\"complexity\" sym=\"evaluate\" was=\"10\" now=\"25\" bar=\"15\" p=\"src/calc.rs:10\" gating=\"1\" next=\"--expand=src/calc.rs:evaluate\"/>"
    ));
}

#[test]
fn test_changed_callable_requires_a_changed_file() {
    let interner = Interner::new();
    let mut ingest = IngestResult::new();
    ingest.files.push(FileInfo {
        id: 0,
        path: interner.intern("src/a.rs"),
        lang: Lang::Rust,
        line_count: 20,
        byte_size: 200,
    });
    let sym = Symbol::new(
        0,
        interner.intern("dup_fn"),
        interner.intern("src/a.rs::dup_fn"),
        SymKind::Function,
        Lang::Rust,
        0,
        5,
    );
    ingest.symbols.push(sym);
    let changed = vec!["src/a.rs".to_string()];
    assert!(is_changed_callable(&sym, "src/a.rs", &changed));
    assert!(!is_changed_callable(&sym, "src/b.rs", &changed));
}

/// (kind, gating, new-symbol, now) of each row a clone group of `helper` and `copy` yields.
type CloneRows = Vec<(String, bool, bool, u32)>;

fn clone_rows(helper: MemberStatus, copy: MemberStatus) -> CloneRows {
    let registry =
        ripwire_rs::LanguageRegistry::new().unwrap_or_else(|e| panic!("registry: {e:?}"));
    let interner = Interner::new();
    let source = b"fn helper(x: u32) -> u32 {\n    x + 1\n}\n\nfn copy(x: u32) -> u32 {\n    x + 1\n}\n\nfn first() -> u32 {\n    helper(1)\n}\n\nfn second() -> u32 {\n    helper(2)\n}\n";
    let ingest = ripwire_rs::ingest_in_memory_files(
        &[("src/calc.rs", Lang::Rust, source.as_slice())],
        &registry,
        &interner,
    );
    let graph = Graph::build(&ingest, &interner);
    let pr = graph.page_rank(&ripwire_rs::PageRankConfig::default());
    let sources = [("src/calc.rs", source.as_slice())];
    let state = QueryContext {
        root: ":memory:",
        ingest: &ingest,
        graph: &graph,
        pr: &pr,
        interner: &interner,
        sources: &sources,
        commits: None,
        at: None,
    };
    let id_of = |name: &str| {
        ingest
            .symbols
            .iter()
            .find(|s| interner.resolve(&s.name) == name)
            .map(|s| s.id)
            .unwrap_or_else(|| panic!("{name} indexed"))
    };
    let group = CloneGroup {
        members: vec![id_of("copy"), id_of("helper")],
        clone_type: CloneType::Type1,
        token_count: 80,
        similarity: 1.0,
        idiom: CloneIdiom::None,
        tokens_saved: 80,
    };
    let status = |sym: &Symbol| {
        if interner.resolve(&sym.name) == "helper" {
            helper
        } else {
            copy
        }
    };
    let mut regs = Vec::new();
    collect_changed_clone_regressions(&[group], &state, &status, &mut regs);
    regs.into_iter()
        .map(|r| (r.kind, r.is_gating, r.is_new_symbol, r.now_val))
        .collect()
}

#[test]
fn test_clone_groups_gate_unless_every_member_is_new() {
    use MemberStatus::{New, Touched, Untouched};
    let dup = |gating: bool, new: bool| ("duplication".to_string(), gating, new, 80);
    let reused = ("new-clone-of-reused-helper".to_string(), true, false, 2);
    let cases: [(MemberStatus, MemberStatus, CloneRows); 4] = [
        (Untouched, Untouched, vec![]),
        (New, New, vec![dup(false, true)]),
        (Touched, New, vec![dup(true, false)]),
        (Untouched, New, vec![reused, dup(true, false)]),
    ];
    for (helper, copy, want) in cases {
        assert_eq!(
            clone_rows(helper, copy),
            want,
            "helper {helper:?}, copy {copy:?}"
        );
    }
}

#[test]
fn test_classify_numeric_matches_upstream_materiality() {
    use NumericSeverity::{Major, Minor};
    let cases = [
        ((59, 61, 60), Some(Major)),
        ((5, 6, 5), Some(Minor)),
        ((128, 161, 60), Some(Major)),
        ((74, 92, 60), Some(Minor)),
        ((20, 21, 15), Some(Minor)),
        ((4, 10, 15), Some(Minor)),
        ((10, 11, 15), None),
        ((4, 9, 15), None),
        ((7, 7, 15), None),
    ];
    for ((was, now, bar), want) in cases {
        assert_eq!(
            classify_numeric(was, now, bar),
            want,
            "{was}->{now} bar {bar}"
        );
    }
}

#[test]
fn test_body_text_kinds_ignore_literals_and_read_comments_for_markers() {
    let kinds = |src: &str, lang: Lang| body_text_kinds(&mask_source(src, lang));

    let quoted = "fn f() { let s = \"TODO: catch {} todo!( std::unique(\"; }";
    assert!(kinds(quoted, Lang::Rust).is_empty());
    assert_eq!(
        kinds("fn f() { // TODO: wire it\n}", Lang::Rust),
        ["placeholder"]
    );
    assert_eq!(kinds("fn f() { todo!() }", Lang::Rust), ["placeholder"]);
    assert_eq!(
        kinds(
            "def f():\n    try:\n        g()\n    except:\n        pass\n",
            Lang::Python
        ),
        ["error-masking"]
    );
    assert_eq!(
        kinds("void f() { try { g(); } catch (...) { } }", Lang::Cpp),
        ["error-masking"]
    );
    assert_eq!(
        kinds("void f() { std::unique(v.begin(), v.end()); }", Lang::Cpp),
        ["defect-shape"]
    );
    assert!(
        kinds(
            "void f() { std::sort(a, b); std::unique(a, b); }",
            Lang::Cpp
        )
        .is_empty()
    );
}

#[test]
fn test_stale_rows_collapse_unless_show_stale() {
    let snap = QualitySnapshot::default();
    let mut report = compute_quality_delta_with_acks(&snap, &snap, "git-HEAD", None);
    let stale = |kind: &str, key: &str| StaleAck {
        kind: kind.to_string(),
        key: key.to_string(),
        why: "finding-gone",
        sym: key.to_string(),
        path: "src/a.rs:1".to_string(),
    };
    report.stale_acks = vec![
        stale("complexity", "k1"),
        stale("dead-code:new-symbol", "k2"),
        stale("complexity", "k3"),
    ];

    report.stale_collapse_replay = Some("--quality-delta --scope=src".to_string());
    let collapsed = report.to_xml_string();
    assert!(collapsed.contains("stale=\"3\""));
    assert!(collapsed.contains("stale_by_kind=\"complexity:2,dead-code:1\""));
    assert!(collapsed.contains("stale_next=\"--quality-delta --scope=src --show-stale\""));
    assert!(!collapsed.contains("<sa "));

    report.stale_collapse_replay = None;
    let full = report.to_xml_string();
    assert_eq!(full.matches("<sa ").count(), 3);
    assert!(!full.contains(" stale_by_kind=\""));
}

#[test]
fn test_ack_only_filter_marks_and_records_matching_rows() {
    let snap = QualitySnapshot::default();
    let mut report = compute_quality_delta_with_acks(&snap, &snap, "git-HEAD", None);
    let row = |kind: &str, sym: &str| QualityRegression {
        kind: kind.to_string(),
        sym_name: sym.to_string(),
        file_path: "src/a.rs".to_string(),
        line: 3,
        was_val: 10,
        now_val: 20,
        is_gating: true,
        is_new_symbol: false,
        renamed_from: None,
        ..QualityRegression::default()
    };
    report.regressions = vec![
        row("complexity", "calc"),
        row("nesting", "walk"),
        row("duplication", "calc"),
    ];
    let mut ledger = Vec::new();
    let cid_for = |r: &QualityRegression| (r.kind != "duplication").then_some(0xabcu64);
    ack_matching_regressions(
        &mut report,
        &split_ack_patterns(" complexity ,duplication"),
        "why",
        cid_for,
        &mut ledger,
    )
    .unwrap();
    let text = String::from_utf8(ledger).unwrap();
    let lines: Vec<&str> = text.lines().collect();
    assert_eq!(lines.len(), 2);
    assert!(lines[0].starts_with("ack complexity calc 20 cid=0000000000000abc now=20"));
    assert!(lines[0].ends_with("p=src/a.rs:3 why"));
    assert!(lines[1].starts_with("ack duplication calc 20 now=20"));
    assert!(!text.contains("cid=0000000000000000"));
    assert_eq!(report.acked_count, 2);
    assert!(!report.regressions[0].is_gating);
    assert!(report.regressions[1].is_gating);
    assert_eq!(stale_replay_for(Some("src")), "--quality-delta --scope=src");
}

#[test]
fn test_content_id_survives_reindent_and_self_rename_only() {
    let base = content_id("fn calc(x: i32) -> i32 {\n    x + 1\n}", "calc");
    let reindented = content_id("fn calc(x: i32) -> i32 {\n\t\tx + 1\n}", "calc");
    let renamed = content_id("fn total(x: i32) -> i32 {\n    x + 1\n}", "total");
    let changed = content_id("fn calc(x: i32) -> i32 {\n    x + 2\n}", "calc");
    assert_eq!(base, reindented);
    assert_eq!(base, renamed);
    assert_ne!(base, changed);
    assert_ne!(base, 0);
}

#[test]
fn test_quality_delta_nesting_and_params_regressions() {
    let mut baseline = QualitySnapshot::default();
    baseline
        .ccx_by_sym
        .insert("src/math.rs::deep".to_string(), 5);
    baseline
        .nest_by_sym
        .insert("src/math.rs::deep".to_string(), 2);
    baseline
        .params_by_sym
        .insert("src/math.rs::deep".to_string(), 2);

    let mut working = QualitySnapshot::default();
    working
        .ccx_by_sym
        .insert("src/math.rs::deep".to_string(), 5);
    working
        .nest_by_sym
        .insert("src/math.rs::deep".to_string(), 7);
    working
        .params_by_sym
        .insert("src/math.rs::deep".to_string(), 6);

    let report = compute_quality_delta(&working, &baseline, "test-baseline");
    assert_eq!(report.regressions.len(), 2);
    assert_eq!(report.gating_count, 2);
    assert!(report.has_gating_failures());

    let kinds: Vec<&str> = report.regressions.iter().map(|r| r.kind.as_str()).collect();
    assert!(kinds.contains(&"nesting"));
    assert!(kinds.contains(&"params"));
}

#[test]
fn test_quality_delta_acks_suppression() {
    let mut baseline = QualitySnapshot::default();
    baseline
        .ccx_by_sym
        .insert("src/math.rs::deep".to_string(), 5);
    baseline
        .nest_by_sym
        .insert("src/math.rs::deep".to_string(), 2);

    let mut working = QualitySnapshot::default();
    working
        .ccx_by_sym
        .insert("src/math.rs::deep".to_string(), 5);
    working
        .nest_by_sym
        .insert("src/math.rs::deep".to_string(), 7);

    let acks_content = "ack nesting 70a00a1f5e885d55 10 p=src/math.rs:1 deliberate deep nesting\n";
    let acks = parse_acks_content(acks_content);

    let report = compute_quality_delta_with_acks(&working, &baseline, "test-baseline", Some(&acks));
    assert_eq!(
        (
            report.regressions.len(),
            report.acked_count,
            report.gating_count
        ),
        (0, 1, 0)
    );
}

#[test]
fn test_symbol_matches_and_changed() {
    let mut baseline = QualitySnapshot::default();
    baseline
        .ccx_by_sym
        .insert("src/math.rs::calc".to_string(), 10);
    baseline
        .loc_by_sym
        .insert("src/math.rs::calc".to_string(), 20);

    let interner = Interner::new();
    let sym_name = interner.intern("calc");
    let path = interner.intern("src/math.rs");
    let mut sym = Symbol::new(
        0,
        sym_name,
        interner.intern("src/math.rs::calc"),
        SymKind::Function,
        Lang::Rust,
        0,
        10,
    );
    sym.loc = 30;
    sym.ccx = 10;
    let ingest = IngestResult {
        files: vec![FileInfo {
            id: 0,
            path,
            lang: Lang::Rust,
            byte_size: 100,
            line_count: 100,
        }],
        symbols: vec![sym],
        references: Vec::new(),
        ..IngestResult::default()
    };
    let changed = symbol_matches_and_changed(&sym, "src/math.rs", &ingest, &interner, &baseline);
    assert!(changed.is_some());
}

#[test]
fn test_resolve_delta_head_sha_variants() {
    assert_eq!(resolve_delta_head_sha("1234567+dirty"), "1234567");
    assert_eq!(resolve_delta_head_sha(""), "HEAD");
    assert_eq!(resolve_delta_head_sha("abcdef1"), "abcdef1");
}

#[test]
fn test_apply_cli_delta_options_with_in_memory_writer() {
    let interner = Interner::new();
    let (ingest, graph) = setup_baseline_repository(&interner);
    let sources: [(&str, &[u8]); 0] = [];
    let pr = graph.page_rank(&ripwire_rs::PageRankConfig::default());
    let qc = QueryContext {
        root: ".",
        ingest: &ingest,
        graph: &graph,
        pr: &pr,
        interner: &interner,
        commits: None,
        sources: &sources,
        at: None,
    };

    let snap = compute_snapshot(&ingest, &graph, &interner, "HEAD");
    let mut report = compute_quality_delta_with_acks(&snap, &snap, "git-HEAD", None);
    report.regressions.push(QualityRegression {
        kind: "complexity".to_string(),
        sym_name: "evaluate".to_string(),
        file_path: "src/calc.rs".to_string(),
        line: 10,
        was_val: 1,
        now_val: 10,
        is_gating: true,
        is_new_symbol: false,
        renamed_from: None,
        ..QualityRegression::default()
    });
    report.gating_count = 1;

    let mut written_bytes = Vec::new();
    let opts = DeltaCliOptions {
        scope: Some("src/calc.rs"),
        quality_ack: Some("testing ack writer"),
        ack_only: Some("src/calc.rs"),
        show_stale: false,
        base: None,
    };

    let res =
        apply_cli_delta_options_with_writer(&qc, &mut report, opts, || Ok(&mut written_bytes));
    assert!(res.is_ok());
    assert!(report.stale_collapse_replay.is_some());
    assert_eq!(report.gating_count, 0, "regression should be acknowledged");
    assert!(
        !written_bytes.is_empty(),
        "ack ledger entry should be written"
    );
}

#[test]
fn test_assemble_quality_delta_report_from_facts() {
    let interner = Interner::new();
    let (ingest, graph) = setup_baseline_repository(&interner);
    let calc_code = b"pub fn evaluate(a: i32, b: i32) -> i32 { a + b }\n".as_slice();
    let sources = [("src/calc.rs", calc_code)];
    let commit = ripwire_rs::git::history::CommitInfo {
        id: "c1".to_string(),
        author: "test".to_string(),
        timestamp: 1000,
        changed_files: vec!["src/calc.rs".to_string()],
    };
    let commits = vec![commit.clone(), commit];
    let pr = graph.page_rank(&ripwire_rs::PageRankConfig::default());
    let qc = QueryContext {
        root: ".",
        ingest: &ingest,
        graph: &graph,
        pr: &pr,
        interner: &interner,
        commits: Some(&commits),
        sources: &sources,
        at: None,
    };

    let snap = compute_snapshot(&ingest, &graph, &interner, "HEAD");
    let mut baseline = snap.clone();
    baseline
        .ccx_by_sym
        .insert("src/calc.rs::evaluate".to_string(), 5);
    let changed_files = vec!["src/calc.rs".to_string()];
    let facts = QualityDeltaFacts {
        working: &snap,
        baseline: &baseline,
        source_name: "git-HEAD",
        head_basis: Some("identity"),
        at_stamp: "abc1234",
        changed_files: &changed_files,
        acks: None,
        clones: &[],
    };
    let report = assemble_quality_delta_report(&qc, &facts);
    assert_eq!(report.head_basis, Some("identity"));
    assert_eq!(report.baseline_source, "git-HEAD");
    assert_eq!(report.at_stamp, "abc1234");
    assert_eq!(report.gating_count, 0);
    assert!(
        report
            .regressions
            .iter()
            .any(|r| r.kind == "short-horizon-churn")
    );
    assert!(report.regressions.iter().any(|r| r.kind == "complexity"));
}

#[test]
fn test_churn_regression_reports_every_preexisting_callable_in_file() {
    let interner = Interner::new();
    let mut ingest = IngestResult::new();
    ingest.files.push(FileInfo {
        id: 0,
        path: interner.intern("src/calc.rs"),
        lang: Lang::Rust,
        line_count: 50,
        byte_size: 1000,
    });
    for (id, name, line) in [(0, "evaluate", 10), (1, "combine", 22)] {
        let name = interner.intern(name);
        let mut sym = Symbol::new(id, name, name, SymKind::Function, Lang::Rust, 0, line);
        sym.ccx = 10;
        sym.loc = 25;
        ingest.symbols.push(sym);
    }
    let graph = Graph::build(&ingest, &interner);
    let pr = graph.page_rank(&ripwire_rs::PageRankConfig::default());
    let calc_code = b"pub fn evaluate() {}\npub fn combine() {}\n".as_slice();
    let sources = [("src/calc.rs", calc_code)];
    let commit = ripwire_rs::git::history::CommitInfo {
        id: "c1".to_string(),
        author: "test".to_string(),
        timestamp: 1000,
        changed_files: vec!["src/calc.rs".to_string()],
    };
    let commits = vec![commit.clone(), commit];
    let qc = QueryContext {
        root: ".",
        ingest: &ingest,
        graph: &graph,
        pr: &pr,
        interner: &interner,
        commits: Some(&commits),
        sources: &sources,
        at: None,
    };
    let snap = compute_snapshot(&ingest, &graph, &interner, "HEAD");
    let mut baseline = snap.clone();
    for ccx in baseline.ccx_by_sym.values_mut() {
        *ccx += 1;
    }
    let changed_files = vec!["src/calc.rs".to_string()];
    let facts = QualityDeltaFacts {
        working: &snap,
        baseline: &baseline,
        source_name: "git-HEAD",
        head_basis: Some("identity"),
        at_stamp: "abc1234",
        changed_files: &changed_files,
        acks: None,
        clones: &[],
    };
    let report = assemble_quality_delta_report(&qc, &facts);
    let mut churned: Vec<&str> = report
        .regressions
        .iter()
        .filter(|r| r.kind == "short-horizon-churn")
        .map(|r| r.sym_name.as_str())
        .collect();
    churned.sort_unstable();
    assert_eq!(churned, ["combine", "evaluate"]);
}

#[test]
fn quality_report_preserves_borrowed_type_names_and_quoted_paths() {
    let key = "src/a&\"b.rs::&View<T>::item";
    let mut baseline = QualitySnapshot::default();
    baseline.ccx_by_sym.insert(key.into(), 10);
    let mut working = baseline.clone();
    working.dead_symbols.insert(key.into());
    working.line_by_sym.insert(key.into(), 7);
    let mut report = compute_quality_delta(&working, &baseline, "base<&");
    report.at_stamp = "revision<&".into();
    report.stale_acks.push(StaleAck {
        kind: "complexity".into(),
        key: key.into(),
        why: "missing",
        sym: "&View<T>::item".into(),
        path: "src/a&\"b.rs".into(),
    });
    let xml = report.to_xml_string();
    let document = roxmltree::Document::parse(&xml).unwrap();
    assert_eq!(
        document.root_element().attribute("baseline"),
        Some("base<&")
    );
    assert_eq!(document.root_element().attribute("at"), Some("revision<&"));
    let regression = document
        .descendants()
        .find(|node| node.has_tag_name("r"))
        .unwrap();
    assert_eq!(regression.attribute("kind"), Some("dead-code"));
    assert_eq!(regression.attribute("sym"), Some(key));
    assert_eq!(regression.attribute("p"), Some("src/a&\"b.rs:7"));
    let stale = document
        .descendants()
        .find(|node| node.has_tag_name("sa"))
        .unwrap();
    assert_eq!(stale.attribute("key"), Some(key));
    assert_eq!(stale.attribute("sym"), Some("&View<T>::item"));
    assert_eq!(stale.attribute("p"), Some("src/a&\"b.rs"));
}

#[test]
fn test_quality_delta_report_names_its_merge_base_only_when_measured_from_a_ref() {
    let baseline = QualitySnapshot {
        head_sha: "sha_base".to_string(),
        ..Default::default()
    };
    let header = |base_ref: Option<&str>| {
        let mut report = compute_quality_delta(&baseline, &baseline, "git-ref");
        report.base_ref = base_ref.map(str::to_string);
        let xml = report.to_xml_string();
        let doc = roxmltree::Document::parse(&xml).expect("well-formed xml");
        doc.root_element().attribute("base_ref").map(str::to_string)
    };
    assert_eq!(
        (header(Some("a1b2c3d4e")), header(None)),
        (Some("a1b2c3d4e".to_string()), None)
    );
}

/// Dead-code rows when the `changed` file goes from `before` to `after` and the `unchanged` files stay.
fn dead_rows_when_changed(
    unchanged: &[(&str, Lang, &str)],
    changed: (&str, Lang),
    before: &str,
    after: &str,
) -> Vec<(String, bool, bool)> {
    use ripwire_rs::gate::quality_delta::{WorkingTree, rebuild_baseline};
    let registry =
        ripwire_rs::LanguageRegistry::new().unwrap_or_else(|e| panic!("registry: {e:?}"));
    let interner = Interner::new();
    let (changed_path, changed_lang) = changed;
    let mut files: Vec<_> = unchanged
        .iter()
        .map(|&(path, lang, src)| (path, lang, src.as_bytes()))
        .collect();
    files.push((changed_path, changed_lang, after.as_bytes()));
    let ingest = ripwire_rs::ingest_in_memory_files(&files, &registry, &interner);
    let graph = Graph::build(&ingest, &interner);
    let working = compute_snapshot(&ingest, &graph, &interner, "head");
    let changed_files = [changed_path.to_string()];
    let tree = WorkingTree {
        ingest: &ingest,
        interner: &interner,
        snapshot: &working,
        changed_files: &changed_files,
    };
    let baseline = rebuild_baseline(
        &tree,
        &[(changed_path, changed_lang, before.as_bytes())],
        "base",
    );
    compute_quality_delta(&working, &baseline, "git-ref")
        .regressions
        .into_iter()
        .filter(|r| r.kind == "dead-code")
        .map(|r| (r.sym_name, r.is_gating, r.is_new_symbol))
        .collect()
}

#[test]
fn test_removing_the_last_caller_in_another_file_makes_a_function_newly_dead() {
    let calls = "pub fn user() -> u32 {\n    crate::helper::helper()\n}\n";
    let no_call = "pub fn user() -> u32 {\n    2\n}\n";
    let cases = [
        (
            calls,
            no_call,
            vec![("src/helper.rs::helper".to_string(), true, false)],
        ),
        (no_call, no_call, vec![]),
        (no_call, calls, vec![]),
    ];
    let helper = [(
        "src/helper.rs",
        Lang::Rust,
        "pub fn helper() -> u32 {\n    1\n}\n",
    )];
    for (before, after, want) in cases {
        assert_eq!(
            dead_rows_when_changed(&helper, ("src/user.rs", Lang::Rust), before, after),
            want,
            "{before:?} -> {after:?}"
        );
    }
}

#[test]
fn test_a_reference_reaches_a_baseline_function_in_another_language_only_by_name_alone() {
    let handler = (
        "lib/handlers.dart",
        Lang::Dart,
        "Future<int> createTier(int input) async {\n  return input + 1;\n}\n",
    );
    let ops = (
        "web/ops.ts",
        Lang::TypeScript,
        "export function createTier(input: number): number {\n  return input;\n}\n",
    );
    let imported = |n: u32| {
        format!(
            "import {{ createTier }} from \"./ops\";\n\nexport function submit(): number {{\n  return createTier({n});\n}}\n"
        )
    };
    let member = "export function submit(api: Api): number {\n  return api.createTier(1);\n}\n";
    let no_call = "export function submit(): number {\n  return 2;\n}\n";
    let dead_handler = vec![("lib/handlers.dart::createTier".to_string(), true, false)];
    let cases = [
        (vec![handler, ops], imported(1), imported(2), vec![]),
        (
            vec![handler],
            member.to_string(),
            no_call.to_string(),
            dead_handler,
        ),
    ];
    for (unchanged, before, after, want) in cases {
        assert_eq!(
            dead_rows_when_changed(
                &unchanged,
                ("web/dialog.ts", Lang::TypeScript),
                &before,
                &after
            ),
            want,
            "{before:?} -> {after:?}"
        );
    }
}

/// Runs `body` over an in-memory corpus in `lang`, with the query context a delta gate would build.
fn with_query_context<R>(
    lang: Lang,
    files: &[(&str, &str)],
    body: impl FnOnce(&QueryContext<'_>, &IngestResult, &Interner) -> R,
) -> R {
    let registry =
        ripwire_rs::LanguageRegistry::new().unwrap_or_else(|e| panic!("registry: {e:?}"));
    let interner = Interner::new();
    let slices: Vec<_> = files
        .iter()
        .map(|(p, s)| (*p, lang, s.as_bytes()))
        .collect();
    let ingest = ripwire_rs::ingest_in_memory_files(&slices, &registry, &interner);
    let graph = Graph::build(&ingest, &interner);
    let pr = graph.page_rank(&ripwire_rs::PageRankConfig::default());
    let sources: Vec<(&str, &[u8])> = files.iter().map(|(p, s)| (*p, s.as_bytes())).collect();
    let state = QueryContext {
        root: ":memory:",
        ingest: &ingest,
        graph: &graph,
        pr: &pr,
        interner: &interner,
        sources: &sources.as_slice(),
        commits: None,
        at: None,
    };
    body(&state, &ingest, &interner)
}

/// (gating, minor, idiom) of the duplication row for two threshold ladders in different files.
fn ladder_row(first: &str, second: &str) -> (bool, bool, Option<&'static str>) {
    let files = [("src/grade.rs", first), ("src/bucket.rs", second)];
    with_query_context(Lang::Rust, &files, |state, ingest, interner| {
        let group = CloneGroup {
            members: ingest
                .symbols
                .iter()
                .filter(|s| s.kind == SymKind::Function)
                .map(|s| s.id)
                .collect(),
            clone_type: CloneType::Type2,
            token_count: 40,
            similarity: 1.0,
            idiom: CloneIdiom::ThresholdLadder,
            tokens_saved: 40,
        };
        let status = |s: &Symbol| {
            if ingest.file_path(s.file_id, interner) == "src/grade.rs" {
                MemberStatus::New
            } else {
                MemberStatus::Untouched
            }
        };
        let mut regs = Vec::new();
        collect_changed_clone_regressions(&[group], state, &status, &mut regs);
        let r = &regs[0];
        (r.is_gating, r.is_minor, r.idiom)
    })
}

#[test]
fn test_idiom_ladders_sharing_no_identifier_are_minor_and_shared_ones_gate() {
    let grade = "fn grade(score: u32) -> u32 {\n    if score > 90 {\n        return 1;\n    }\n    if score > 50 {\n        return 2;\n    }\n    3\n}\n";
    let bucket = "fn bucket(size: u32) -> u32 {\n    if size > 9 {\n        return 4;\n    }\n    if size > 5 {\n        return 5;\n    }\n    6\n}\n";
    let shared = "fn bucket(limit: u32) -> u32 {\n    if limit > 9 {\n        return 4;\n    }\n    if limit > 5 {\n        return 5;\n    }\n    6\n}\n";
    let grade_shared = "fn grade(limit: u32) -> u32 {\n    if limit > 90 {\n        return 1;\n    }\n    if limit > 50 {\n        return 2;\n    }\n    3\n}\n";
    assert_eq!(
        (ladder_row(grade, bucket), ladder_row(grade_shared, shared)),
        (
            (false, true, Some("threshold-ladder")),
            (true, false, Some("threshold-ladder"))
        )
    );
}

#[test]
fn test_baseline_paths_read_indexed_and_deleted_files_and_skip_what_the_crawl_left_out() {
    use ripwire_rs::gate::quality_delta::baseline_paths_to_read;
    let registry =
        ripwire_rs::LanguageRegistry::new().unwrap_or_else(|e| panic!("registry: {e:?}"));
    let interner = Interner::new();
    let ingest = ripwire_rs::ingest_in_memory_files(
        &[("src/kept.rs", Lang::Rust, b"fn kept() {}\n".as_slice())],
        &registry,
        &interner,
    );
    // `src/lib.rs` is on disk under this root but not in the index: the crawl left it out.
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let changed: std::collections::HashSet<&str> = [
        "src/kept.rs",
        "src/removed.py",
        "notes.unknownext",
        "src/lib.rs",
        "lib/removed.g.dart",
    ]
    .into_iter()
    .collect();
    assert_eq!(
        baseline_paths_to_read(root, &ingest, &interner, &changed),
        vec![
            ("src/kept.rs", Lang::Rust),
            ("src/removed.py", Lang::Python)
        ]
    );
}

/// Duplication rows for two identical functions, one in the changed file, against a sidecar-style
/// baseline (complexity and size only, no body fingerprints). `bump` moves the changed one's ccx.
fn sidecar_clone_rows(bump: u32) -> usize {
    let body = "fn step(x: u32) -> u32 {\n    let y = x + 1;\n    y * 2\n}\n";
    with_query_context(
        Lang::Rust,
        &[("src/a.rs", body), ("src/b.rs", body)],
        |state, ingest, interner| {
            let working = compute_snapshot(ingest, state.graph, interner, "HEAD");
            let mut baseline = working.clone();
            baseline.body_by_sym.clear();
            *baseline.ccx_by_sym.get_mut("src/a.rs::step").unwrap() += bump;
            let group = CloneGroup {
                members: ingest.symbols.iter().map(|s| s.id).collect(),
                clone_type: CloneType::Type2,
                token_count: 60,
                similarity: 1.0,
                idiom: CloneIdiom::None,
                tokens_saved: 60,
            };
            let changed = vec!["src/a.rs".to_string()];
            let facts = QualityDeltaFacts {
                working: &working,
                baseline: &baseline,
                source_name: "sidecar",
                head_basis: None,
                at_stamp: "abc1234",
                changed_files: &changed,
                acks: None,
                clones: &[group],
            };
            let report = assemble_quality_delta_report(state, &facts);
            report
                .regressions
                .iter()
                .filter(|r| r.kind == "duplication")
                .count()
        },
    )
}

#[test]
fn a_sidecar_baseline_does_not_call_an_unchanged_clone_member_touched() {
    assert_eq!(
        sidecar_clone_rows(0),
        0,
        "unchanged member: no duplication row"
    );
    assert_eq!(
        sidecar_clone_rows(3),
        1,
        "a member whose ccx moved is touched"
    );
}

#[test]
fn a_sidecar_baseline_names_its_file_and_a_git_baseline_does_not() {
    let snap = QualitySnapshot::default();
    let from_sidecar = compute_quality_delta(&snap, &snap, "sidecar").to_xml_string();
    assert!(
        from_sidecar.contains(" sidecar=\".ripwire-rs_quality_baseline\""),
        "{from_sidecar}"
    );
    let from_git = compute_quality_delta(&snap, &snap, "git-HEAD").to_xml_string();
    assert!(!from_git.contains(" sidecar=\""), "{from_git}");
}

#[test]
fn test_an_unchanged_tree_has_no_dead_code_rows_against_itself() {
    use ripwire_rs::gate::quality_delta::{WorkingTree, rebuild_baseline};
    let registry =
        ripwire_rs::LanguageRegistry::new().unwrap_or_else(|e| panic!("registry: {e:?}"));
    let interner = Interner::new();
    let probe = "def classify(a):\n    return a - 1\n";
    let real = "def classify(a):\n    return a * 2\n";
    let user = "from src.real import classify\n\n\ndef main():\n    return classify(1)\n";
    let other = "def untouched(a):\n    return a\n";
    let files = [
        ("src/probe.py", Lang::Python, probe),
        ("src/real.py", Lang::Python, real),
        ("src/user.py", Lang::Python, user),
        ("src/other.py", Lang::Python, other),
    ];
    let slices: Vec<_> = files
        .iter()
        .map(|(p, l, s)| (*p, *l, s.as_bytes()))
        .collect();
    let ingest = ripwire_rs::ingest_in_memory_files(&slices, &registry, &interner);
    let graph = Graph::build(&ingest, &interner);
    let working = compute_snapshot(&ingest, &graph, &interner, "head");
    assert!(working.dead_symbols.contains("src/probe.py::classify"));
    let changed = ["src/other.py".to_string()];
    let tree = WorkingTree {
        ingest: &ingest,
        interner: &interner,
        snapshot: &working,
        changed_files: &changed,
    };
    let baseline = rebuild_baseline(
        &tree,
        &[("src/other.py", Lang::Python, other.as_bytes())],
        "base",
    );
    let rows: Vec<_> = compute_quality_delta(&working, &baseline, "git-ref")
        .regressions
        .into_iter()
        .filter(|r| r.kind == "dead-code")
        .map(|r| r.sym_name)
        .collect();
    assert_eq!(rows, Vec::<String>::new());
}

fn gating_regression(file_path: &str) -> QualityRegression {
    QualityRegression {
        kind: "complexity".to_string(),
        sym_name: "evaluate".to_string(),
        file_path: file_path.to_string(),
        line: 10,
        was_val: 1,
        now_val: 30,
        is_gating: true,
        ..QualityRegression::default()
    }
}

/// Applies `--scope` to one gating finding in `src/calc.rs` (indexed) and one in `tools/gen.rs`.
fn scoped_gating_counts(scope: &'static str) -> std::io::Result<(usize, usize)> {
    let interner = Interner::new();
    let (ingest, graph) = setup_baseline_repository(&interner);
    let sources: [(&str, &[u8]); 0] = [];
    let pr = graph.page_rank(&ripwire_rs::PageRankConfig::default());
    let qc = QueryContext {
        root: ".",
        ingest: &ingest,
        graph: &graph,
        pr: &pr,
        interner: &interner,
        commits: None,
        sources: &sources,
        at: None,
    };
    let snap = compute_snapshot(&ingest, &graph, &interner, "HEAD");
    let mut report = compute_quality_delta_with_acks(&snap, &snap, "git-HEAD", None);
    report.regressions = vec![
        gating_regression("src/calc.rs"),
        gating_regression("tools/gen.rs"),
    ];
    let opts = DeltaCliOptions {
        scope: Some(scope),
        ..DeltaCliOptions::default()
    };
    apply_cli_delta_options_with_writer(&qc, &mut report, opts, || Ok(Vec::new()))?;
    Ok((report.gating_count, report.scoped_out))
}

#[test]
fn scope_gates_only_the_paths_a_substring_or_glob_holds() {
    for scope in [
        "src",
        "src/*",
        "src/**",
        "*.rs,docs",
        "tools/*, src/calc.rs",
    ] {
        let expected = if scope.starts_with("*.rs") || scope.starts_with("tools") {
            (2, 0)
        } else {
            (1, 1)
        };
        assert_eq!(scoped_gating_counts(scope).unwrap(), expected, "{scope}");
    }
}

#[test]
fn scope_that_holds_no_indexed_file_is_an_error_not_a_green_gate() {
    for scope in ["lib/*", "no_such_dir", "src/*.py", "[unclosed"] {
        let error = scoped_gating_counts(scope).unwrap_err();
        assert_eq!(error.kind(), std::io::ErrorKind::InvalidInput, "{scope}");
    }
}

fn duplication_rows(
    lang: Lang,
    paths: [&str; 2],
    first: &str,
    second: &str,
) -> Vec<(bool, bool, Option<&'static str>)> {
    let files = [(paths[0], first), (paths[1], second)];
    with_query_context(lang, &files, |state, ingest, interner| {
        let sources: std::collections::HashMap<String, Vec<u8>> = files
            .iter()
            .map(|(p, s)| ((*p).to_string(), s.as_bytes().to_vec()))
            .collect();
        let clones = ripwire_rs::find_clones(
            ingest,
            interner,
            40,
            ripwire_rs::CloneSource::Sources(&sources),
        );
        let status = |s: &Symbol| {
            if ingest.file_path(s.file_id, interner) == paths[1] {
                MemberStatus::New
            } else {
                MemberStatus::Untouched
            }
        };
        let mut regs = Vec::new();
        collect_changed_clone_regressions(&clones, state, &status, &mut regs);
        regs.iter()
            .filter(|r| r.kind == "duplication")
            .map(|r| (r.is_gating, r.is_minor, r.idiom))
            .collect()
    })
}

#[test]
fn guarded_calls_to_different_operations_are_minor_and_a_copied_one_gates() {
    let notify = "Future<void> notifyDesk(CallState state) async {\n  try {\n    await deskClient().openTicket(state.callId, state.fromNumber, state.toNumber, _deskUser);\n  } catch (e, s) {\n    _log.warning(\"Unable to open a desk ticket for call ${state.callId}\", e, s);\n  }\n}\n";
    let record = "class Ledger {\n  Future<void> recordTransfer(Refund refund, String transferId) async {\n    try {\n      await Refund.setColumns(_db.connection, refund.id, {'transfer_id': transferId});\n    } catch (e, s) {\n      _log.severe('Refund ${refund.id} paid as $transferId but the id was not saved', e, s);\n    }\n  }\n}\n";
    let copied = "class Ledger {\n  Future<void> notifyAgain(CallState state) async {\n    try {\n      await deskClient().openTicket(state.callId, state.fromNumber, state.toNumber, _deskUser);\n    } catch (e, s) {\n      _log.severe(\"Unable to reopen a desk ticket for call ${state.callId}\", e, s);\n    }\n  }\n}\n";
    let paths = ["lib/desk.dart", "lib/ledger.dart"];
    assert_eq!(
        duplication_rows(Lang::Dart, paths, notify, record),
        vec![(false, true, Some("guarded-call"))]
    );
    assert_eq!(
        duplication_rows(Lang::Dart, paths, notify, copied),
        vec![(true, false, Some("guarded-call"))]
    );
}

#[test]
fn python_guarded_call_requires_one_statement_in_each_arm_and_no_other_work() {
    let wrapper = |name: &str, operation: &str, guarded: &str, recovery: &str, tail: &str| {
        format!(
            "def {name}():\n    try:\n        {operation}('owner', 'region', 'item', 'category', 'priority', 'reason', 'source')\n{guarded}    except ServiceError as error:\n        queue.record_failure(error, 'failed', 'retry', 'urgent', 'worker', 'internal', 'batch', 'service')\n{recovery}{tail}"
        )
    };
    let paths = ["src/desk.py", "src/ledger.py"];
    for (guarded, recovery, tail, want) in [
        ("", "", "", (false, true, Some("guarded-call"))),
        ("        persist_state()\n", "", "", (true, false, None)),
        ("", "        rollback_batch()\n", "", (true, false, None)),
        ("", "", "    publish_status()\n", (true, false, None)),
        (
            "",
            "",
            "    finally:\n        release_resources()\n",
            (true, false, None),
        ),
    ] {
        let first = wrapper("notify", "open_ticket", guarded, recovery, tail);
        let second = wrapper(
            "record",
            "save_transfer",
            &guarded.replace("persist_state", "flush_pending"),
            recovery,
            tail,
        );
        assert_eq!(
            duplication_rows(Lang::Python, paths, &first, &second),
            vec![want],
            "{first}"
        );
    }
}

#[test]
fn rust_test_functions_are_run_by_the_harness_and_never_dead() {
    let source = "pub fn unused(x: u32) -> u32 {\n    x + 1\n}\n\n#[cfg(test)]\nmod tests {\n    #[test]\n    fn adds_one() {\n        assert_eq!(super::unused(1), 2);\n    }\n\n    #[tokio::test]\n    async fn runs_async() {\n        assert!(true);\n    }\n\n    /// A documented case.\n    #[test]\n    #[should_panic]\n    fn panics() {\n        panic!(\"boom\");\n    }\n\n    #[inline]\n    fn helper() -> u32 {\n        1\n    }\n}\n";
    let dead = with_query_context(
        Lang::Rust,
        &[("src/lib.rs", source)],
        |state, ingest, interner| {
            let mut dead: Vec<String> = compute_snapshot(ingest, state.graph, interner, "head")
                .dead_symbols
                .into_iter()
                .collect();
            dead.sort();
            dead
        },
    );
    assert_eq!(dead, vec!["src/lib.rs::tests::helper".to_string()]);
}
