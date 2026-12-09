use crate::domain::{IngestResult, Interner};
use crate::query::SourceReader;
use serde_json::Value;

pub fn collect_file_wanted_tokens(
    bytes: &[u8],
    wants_first: &[bool; 256],
    wanted: &std::collections::HashSet<String>,
) -> Vec<String> {
    let mut found = Vec::new();
    for tok in bytes.split(|&b| !b.is_ascii_alphanumeric() && b != b'_') {
        if tok.len() >= 4
            && wants_first[tok[0] as usize]
            && let Ok(s) = std::str::from_utf8(tok)
            && wanted.contains(s)
        {
            found.push(s.to_string());
        }
    }
    found
}

pub fn filter_present_in_sources_drift(
    sources: &(impl SourceReader + ?Sized),
    ingest: &IngestResult,
    interner: &Interner,
    extra_paths: &[String],
    drift_items: &mut Vec<Value>,
) {
    use rayon::prelude::*;
    let wanted: std::collections::HashSet<String> = drift_items
        .iter()
        .filter(|d| d["kind"].as_str() == Some("symbol"))
        .filter_map(|d| d["referenced"].as_str().map(str::to_string))
        .collect();
    if wanted.is_empty() {
        return;
    }
    let mut wants_first = [false; 256];
    for w in &wanted {
        if let Some(&b) = w.as_bytes().first() {
            wants_first[b as usize] = true;
        }
    }
    // A name can live in a file no grammar indexes (YAML, a Makefile), so the walk is read as well.
    let corpus = sources.corpus();
    let mut paths: std::collections::BTreeSet<&str> =
        corpus.rel_paths.iter().map(String::as_str).collect();
    paths.extend(extra_paths.iter().map(String::as_str));
    for file in &ingest.files {
        let path = interner.resolve(&file.path);
        if file.lang.semantics().is_prose_document() {
            paths.remove(path);
        } else {
            paths.insert(path);
        }
    }
    let found_in_code: std::collections::HashSet<String> = paths
        .into_par_iter()
        .flat_map_iter(|rel| {
            sources
                .read(rel)
                .map(|bytes| collect_file_wanted_tokens(&bytes, &wants_first, &wanted))
                .unwrap_or_default()
        })
        .collect();
    drift_items.retain(|d| {
        if d["kind"].as_str() == Some("symbol")
            && let Some(sym) = d["referenced"].as_str()
        {
            !found_in_code.contains(sym)
        } else {
            true
        }
    });
}
