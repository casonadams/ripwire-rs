use super::acks::{
    DEFAULT_ACKS_FILE, ack_matching_regressions, regression_content_id, split_ack_patterns,
};
use super::model::{DeltaCliOptions, QualityDeltaReport, QualityRegression};
use super::render::stale_replay_for;
use crate::query::commands::QueryContext;
use globset::{Glob, GlobMatcher};
use std::io;
use std::path::Path;

/// One `--scope` pattern: a glob when it holds `*`, `?` or `[`, otherwise a path substring.
enum ScopePattern<'a> {
    Substring(&'a str),
    Glob(GlobMatcher),
}

impl<'a> ScopePattern<'a> {
    fn parse(pattern: &'a str) -> io::Result<Self> {
        if !pattern.contains(['*', '?', '[']) {
            return Ok(Self::Substring(pattern));
        }
        let glob = Glob::new(pattern).map_err(|error| {
            io::Error::new(io::ErrorKind::InvalidInput, format!("--scope: {error}"))
        })?;
        Ok(Self::Glob(glob.compile_matcher()))
    }

    fn holds(&self, path: &str) -> bool {
        match self {
            Self::Substring(part) => path.contains(part),
            Self::Glob(glob) => glob.is_match(path),
        }
    }
}

/// Parses a comma-separated `--scope`. A pattern that holds no indexed file is an error: it would
/// demote every finding and turn the gate green without checking anything.
fn parse_scope_patterns<'a>(
    state: &QueryContext<'_>,
    scope_spec: &'a str,
) -> io::Result<Vec<ScopePattern<'a>>> {
    let patterns = scope_spec
        .split(',')
        .map(|pattern| ScopePattern::parse(pattern.trim()))
        .collect::<io::Result<Vec<_>>>()?;
    let files = &state.ingest.files;
    let holds_a_file = |pattern: &ScopePattern<'_>| {
        files
            .iter()
            .any(|file| pattern.holds(state.ingest.file_path(file.id, state.interner)))
    };
    if patterns.iter().any(holds_a_file) {
        return Ok(patterns);
    }
    Err(io::Error::new(
        io::ErrorKind::InvalidInput,
        format!("--scope={scope_spec} matches no indexed file, so no finding could gate"),
    ))
}

/// Demotes every gating regression outside the scope and returns how many it demoted.
fn filter_regressions_by_scope(
    state: &QueryContext<'_>,
    regressions: &mut [QualityRegression],
    scope_spec: &str,
) -> io::Result<usize> {
    let in_scope: Box<dyn Fn(&str) -> bool> = if scope_spec == "diff" {
        let changed =
            crate::git::repo::working_tree_changes(state.root).map_err(io::Error::other)?;
        Box::new(move |path| changed.iter().any(|cf| path == cf || path.ends_with(cf)))
    } else {
        let patterns = parse_scope_patterns(state, scope_spec)?;
        Box::new(move |path| patterns.iter().any(|pattern| pattern.holds(path)))
    };
    let mut scoped_out = 0;
    for r in regressions {
        if r.is_gating && !in_scope(&r.file_path) {
            r.is_gating = false;
            scoped_out += 1;
        }
    }
    Ok(scoped_out)
}

pub fn apply_cli_delta_options_with_writer<W: std::io::Write>(
    state: &QueryContext<'_>,
    report: &mut QualityDeltaReport,
    opts: DeltaCliOptions<'_>,
    ack_writer: impl FnOnce() -> io::Result<W>,
) -> io::Result<()> {
    let scope_opt = opts.scope.filter(|s| !s.is_empty());
    if let Some(scope_spec) = scope_opt {
        report.scoped_out =
            filter_regressions_by_scope(state, &mut report.regressions, scope_spec)?;
    }
    if !opts.show_stale {
        report.stale_collapse_replay = Some(stale_replay_for(scope_opt));
    }
    if let Some(reason) = opts.quality_ack {
        let ack_pats = opts.ack_only.map(split_ack_patterns).unwrap_or_default();
        let mut file = ack_writer()?;
        let cid_for = |r: &QualityRegression| regression_content_id(state, r);
        ack_matching_regressions(report, &ack_pats, reason, cid_for, &mut file)?;
    }
    report.gating_count = report.regressions.iter().filter(|r| r.is_gating).count();
    report.minor_count = report.regressions.len().saturating_sub(report.gating_count);
    Ok(())
}

pub fn apply_cli_delta_options(
    state: &QueryContext<'_>,
    report: &mut QualityDeltaReport,
    opts: DeltaCliOptions<'_>,
) -> io::Result<()> {
    apply_cli_delta_options_with_writer(state, report, opts, || {
        std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(Path::new(state.root).join(DEFAULT_ACKS_FILE))
    })
}
