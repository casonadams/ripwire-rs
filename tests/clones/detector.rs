use ripwire_rs::serialize::PageRequest;
use ripwire_rs::{
    CloneIdiom, CloneSource, CloneType, Interner, Lang, LanguageRegistry, find_clones,
    ingest_in_memory_files, render_clones_xml,
};
use std::collections::HashMap;

#[test]
fn test_clone_type1_and_type2_detection() {
    let interner = Interner::new();
    let registry = LanguageRegistry::new().unwrap();

    let code1 = b"fn func_one(a: i32, b: i32) -> i32 {\n    let sum = a + b;\n    let prod = a * b;\n    return sum + prod + 100;\n}\n";
    let code2 = b"fn func_two(a: i32, b: i32) -> i32 {\n    let sum = a + b;\n    let prod = a * b;\n    return sum + prod + 100;\n}\n";
    let code3 = b"fn func_three(x: i32, y: i32) -> i32 {\n    let alpha = x + y;\n    let beta = x * y;\n    return alpha + beta + 100;\n}\n";

    let mut sources = HashMap::new();
    sources.insert("src/a.rs".into(), code1.to_vec());
    sources.insert("src/b.rs".into(), code2.to_vec());
    sources.insert("src/c.rs".into(), code3.to_vec());

    let ingest = ingest_in_memory_files(
        &[
            ("src/a.rs", Lang::Rust, code1),
            ("src/b.rs", Lang::Rust, code2),
            ("src/c.rs", Lang::Rust, code3),
        ],
        &registry,
        &interner,
    );

    let clones = find_clones(&ingest, &interner, 10, CloneSource::Sources(&sources));
    assert!(!clones.is_empty(), "Should detect clone group");
    assert_eq!(clones[0].members.len(), 3);
    assert_eq!(clones[0].clone_type, CloneType::Type2);
    let xml = render_clones_xml(&clones, &ingest, &interner, PageRequest::default());
    assert!(xml.contains("<clones schema=\"ripwire-rs.clones/v1\""));
    assert!(xml.contains("<f n=\"func_one\""));
    assert!(xml.contains("<group type=\"2\""));
    assert_eq!(CloneIdiom::None.as_str(), None);
    assert_eq!(
        CloneIdiom::ThresholdLadder.as_str(),
        Some("threshold-ladder")
    );
    assert_eq!(
        CloneIdiom::SwitchNameTable.as_str(),
        Some("switch-name-table")
    );
    assert_eq!(CloneIdiom::BuilderChain.as_str(), Some("builder-chain"));
}

#[test]
fn type3_groups_form_only_for_near_miss_bodies() {
    let near_base = b"fn process_items(items: &[i32]) -> i32 {\n    let mut total = 0;\n    for &item in items {\n        if item > 0 {\n            total += item * 2;\n        }\n    }\n    total\n}\n";
    let near_edit = b"fn process_values(values: &[i32]) -> i32 {\n    let mut total = 0;\n    let bonus = 1;\n    for &elem in values {\n        if elem > 0 {\n            total += elem * 2;\n        }\n    }\n    total + bonus\n}\n";
    let directory = b"fn compute_directory(path: &str) -> String {\n    Path::new(path)\n        .parent()\n        .and_then(|p| p.to_str())\n        .filter(|s| !s.is_empty())\n        .unwrap_or(\".\")\n        .to_string()\n}\n";
    let names = b"fn names(xml: &str) -> BTreeSet<String> {\n    roxmltree::Document::parse(xml)\n        .unwrap()\n        .descendants()\n        .filter_map(|node| node.attribute(\"n\"))\n        .map(str::to_owned)\n        .collect()\n}\n";
    let near_files: &[(&str, Lang, &[u8])] = &[
        ("src/base.rs", Lang::Rust, near_base),
        ("src/near.rs", Lang::Rust, near_edit),
    ];
    let unrelated_files: &[(&str, Lang, &[u8])] = &[
        ("src/gate/seams.rs", Lang::Rust, directory),
        ("tests/cli/dispatch_contract.rs", Lang::Rust, names),
    ];
    for (files, expect_type3) in [(near_files, true), (unrelated_files, false)] {
        let interner = Interner::new();
        let registry = LanguageRegistry::new().unwrap();
        let sources: HashMap<String, Vec<u8>> = files
            .iter()
            .map(|&(path, _, src)| (path.to_string(), src.to_vec()))
            .collect();
        let ingest = ingest_in_memory_files(files, &registry, &interner);
        let clones = find_clones(&ingest, &interner, 10, CloneSource::Sources(&sources));
        let type3: Vec<_> = clones
            .iter()
            .filter(|g| g.clone_type == CloneType::Type3)
            .collect();
        if expect_type3 {
            assert_eq!(type3.len(), 1, "Expected one Type-3 near-miss clone");
            assert_eq!(type3[0].members.len(), 2);
            assert!(type3[0].similarity >= 0.80 && type3[0].similarity < 1.0);
        } else {
            assert!(
                type3.is_empty(),
                "unrelated chains reached the Type-3 floor: {:?}",
                clones.iter().map(|g| g.similarity).collect::<Vec<_>>()
            );
        }
    }
}

#[test]
fn clone_report_honors_limit_and_offset() {
    let interner = Interner::new();
    let registry = LanguageRegistry::new().unwrap();
    let sum = |name: &str| {
        format!(
            "fn {name}(a: i32, b: i32) -> i32 {{\n    let sum = a + b;\n    let prod = a * b;\n    return sum + prod + 100;\n}}\n"
        )
    };
    let sign = |name: &str| {
        format!(
            "fn {name}(v: i32) -> i32 {{\n    if v > 0 {{\n        return v * 2;\n    }}\n    return v - 1;\n}}\n"
        )
    };
    let bodies = [sum("one"), sum("two"), sign("pos"), sign("neg")];
    let paths = ["src/a.rs", "src/b.rs", "src/c.rs", "src/d.rs"];
    let files: Vec<_> = paths
        .iter()
        .zip(&bodies)
        .map(|(p, b)| (*p, Lang::Rust, b.as_bytes()))
        .collect();
    let sources: HashMap<String, Vec<u8>> = paths
        .iter()
        .zip(&bodies)
        .map(|(p, b)| ((*p).into(), b.as_bytes().to_vec()))
        .collect();
    let ingest = ingest_in_memory_files(&files, &registry, &interner);
    let clones = find_clones(&ingest, &interner, 10, CloneSource::Sources(&sources));
    assert_eq!(clones.len(), 2);
    let report = |limit, offset, budget| {
        let page = PageRequest {
            limit,
            offset,
            budget,
        };
        let xml = render_clones_xml(&clones, &ingest, &interner, page);
        let doc = roxmltree::Document::parse(&xml).unwrap();
        let root = doc.root_element();
        let groups = doc
            .descendants()
            .filter(|n| n.has_tag_name("group"))
            .count();
        (
            groups,
            root.attribute("shown").map(str::to_string),
            root.attribute("has_more").map(str::to_string),
        )
    };
    assert_eq!(report(None, None, None).0, 2);
    assert_eq!(report(None, None, Some(usize::MAX)).0, 2);
    assert_eq!(
        report(None, None, Some(1)),
        (1, Some("1".into()), Some("1".into()))
    );
    assert_eq!(
        report(Some(1), None, Some(usize::MAX)),
        (1, Some("1".into()), Some("1".into()))
    );
    assert_eq!(
        report(Some(1), Some(1), None),
        (1, Some("1".into()), Some("0".into()))
    );
}

#[test]
fn test_clones_touching_a_file_keep_only_groups_with_a_member_there() {
    let interner = Interner::new();
    let registry = LanguageRegistry::new().unwrap();
    let near = |name: &str, last: &str| {
        format!(
            "fn {name}(a: i32, b: i32) -> i32 {{\n    let sum = a + b;\n    let prod = a * b;\n    let diff = a - b;\n    let quot = a / b;\n    return sum + prod + diff + quot + {last};\n}}\n"
        )
    };
    let other = |name: &str| {
        format!(
            "fn {name}(items: &[u8]) -> usize {{\n    let mut count = 0;\n    for item in items {{\n        if *item > 10 {{\n            count += 1;\n        }}\n    }}\n    count\n}}\n"
        )
    };
    let files = [
        ("src/changed.rs", near("edited", "1")),
        ("src/peer.rs", near("peer", "2")),
        ("src/c.rs", other("count_big")),
        ("src/d.rs", other("count_large")),
    ];
    let sources: HashMap<String, Vec<u8>> = files
        .iter()
        .map(|(p, s)| ((*p).to_string(), s.as_bytes().to_vec()))
        .collect();
    let slices: Vec<_> = files
        .iter()
        .map(|(p, s)| (*p, Lang::Rust, s.as_bytes()))
        .collect();
    let ingest = ingest_in_memory_files(&slices, &registry, &interner);
    let focus: std::collections::HashSet<u32> = [0].into_iter().collect();
    let groups = ripwire_rs::find_clones_touching(
        &ingest,
        &interner,
        10,
        CloneSource::Sources(&sources),
        &focus,
    );
    let names: Vec<Vec<&str>> = groups
        .iter()
        .map(|g| {
            g.members
                .iter()
                .map(|&m| interner.resolve(&ingest.symbols[m as usize].name))
                .collect()
        })
        .collect();
    assert_eq!(names, vec![vec!["edited", "peer"]]);
}

fn sql_clone_count(files: &[(&str, &str)], focused: bool) -> usize {
    let interner = Interner::new();
    let registry = LanguageRegistry::new().unwrap();
    let sources: HashMap<String, Vec<u8>> = files
        .iter()
        .map(|(p, s)| ((*p).to_string(), s.as_bytes().to_vec()))
        .collect();
    let slices: Vec<_> = files
        .iter()
        .map(|(p, s)| (*p, Lang::Sql, s.as_bytes()))
        .collect();
    let ingest = ingest_in_memory_files(&slices, &registry, &interner);
    let source = CloneSource::Sources(&sources);
    if focused {
        let edited = ingest
            .files
            .iter()
            .find(|f| interner.resolve(&f.path) == files[1].0)
            .unwrap()
            .id;
        ripwire_rs::find_clones_touching(&ingest, &interner, 40, source, &[edited].into()).len()
    } else {
        find_clones(&ingest, &interner, 40, source).len()
    }
}

fn sql_function(declaration: &str, status: &str) -> String {
    format!(
        "{declaration}\nRETURNS TABLE (item_id uuid, tags text[])\nLANGUAGE sql\nSTABLE\nAS $$\n  SELECT i.id, coalesce(a.tags, b.tags)\n    FROM public.items i\n    LEFT JOIN public.item_tags a ON a.item_id = i.id\n    LEFT JOIN public.group_tags b ON b.group_id = i.group_id\n   WHERE i.owner_id::text = p_owner::text AND i.status = '{status}';\n$$;\n"
    )
}

fn assert_sql_clone_count(original: &str, edited: &str, want: usize) {
    let original = sql_function(original, "live");
    let revised = sql_function(edited, "published");
    let files = [
        ("db/migrations/001_tags.sql", original.as_str()),
        ("db/migrations/002_tags.sql", revised.as_str()),
    ];
    for focused in [false, true] {
        assert_eq!(
            sql_clone_count(&files, focused),
            want,
            "{edited}, focused={focused}"
        );
    }
}

const CREATE_TAGS: &str = "CREATE FUNCTION public.item_tags(p_owner uuid)";

#[test]
fn a_later_migration_replacing_a_sql_function_is_not_a_clone_of_it() {
    assert_sql_clone_count(
        CREATE_TAGS,
        "CREATE OR REPLACE FUNCTION public.item_tags(p_owner uuid)",
        0,
    );
}

#[test]
fn distinct_or_ambiguous_sql_functions_still_report_clones() {
    for edited in [
        "CREATE OR REPLACE FUNCTION public.group_tags(p_owner uuid)",
        "CREATE OR REPLACE FUNCTION archive.item_tags(p_owner uuid)",
        "CREATE OR REPLACE FUNCTION public.item_tags(p_owner text)",
        CREATE_TAGS,
    ] {
        assert_sql_clone_count(CREATE_TAGS, edited, 1);
    }
    assert_sql_clone_count(
        "CREATE FUNCTION item_tags(p_owner uuid)",
        "CREATE OR REPLACE FUNCTION item_tags(p_owner uuid)",
        1,
    );
}
