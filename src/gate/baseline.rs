use crate::domain::{IngestResult, Interner, SymKind};
use crate::gate::rename::BodyFingerprint;
use crate::graph::Graph;
use std::collections::{HashMap, HashSet};
use std::fs;
use std::io::{self, Write};
use std::path::Path;

pub const DEFAULT_BASELINE_FILE: &str = ".ripwire-rs_quality_baseline";

/// Snapshot of repository code quality metrics at a specific commit.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct QualitySnapshot {
    pub head_sha: String,
    pub dirty: bool,
    pub absorbed: usize,
    pub ccx_by_sym: HashMap<String, u32>,
    pub loc_by_sym: HashMap<String, u32>,
    pub cx_by_sym: HashMap<String, u32>,
    pub nest_by_sym: HashMap<String, u16>,
    pub params_by_sym: HashMap<String, u16>,
    pub dead_symbols: HashSet<String>,
    pub public_api: HashSet<String>,
    pub line_by_sym: HashMap<String, u32>,
    /// Body shapes of the callables in the changed files, for rename pairing. In memory only: never
    /// serialized, so a pinned sidecar baseline carries none and pairs no renames.
    pub body_by_sym: HashMap<String, BodyFingerprint>,
}

pub(crate) fn symbol_canonical_key(sym_name: &str, file_path: &str, scope: Option<&str>) -> String {
    match scope {
        Some(sc) => format!("{file_path}::{sc}::{sym_name}"),
        None => format!("{file_path}::{sym_name}"),
    }
}

/// Which definitions a bare name written in one file can mean: a file that defines or binds the name
/// itself means its own, not a definition in another file.
pub(crate) struct NameScope {
    defined: Vec<HashSet<lasso::Spur>>,
    scopes: crate::resolve::LocalScopes,
    /// `(file, name)` pairs whose every reference in the file is bound to another definition.
    excused: HashSet<(u32, lasso::Spur)>,
    /// Per file, the indexed files its imports resolve to.
    imports: Vec<HashSet<u32>>,
    /// Per name, the files that define it at module level.
    definers: HashMap<lasso::Spur, Vec<u32>>,
    /// The names each file imports from a package outside the index.
    outside: crate::resolve::ReexportTable,
    /// Per file and imported name, the files a `from pkg import name` binds it from.
    named_imports: HashMap<(u32, lasso::Spur), Vec<u32>>,
}

impl NameScope {
    pub(crate) fn of(ingest: &IngestResult, graph: &Graph, interner: &Interner) -> Self {
        let mut definers: HashMap<lasso::Spur, Vec<u32>> = HashMap::new();
        for sym in ingest.symbols.iter().filter(|sym| sym.scope.is_none()) {
            definers.entry(sym.name).or_default().push(sym.file_id);
        }
        let mut defined = vec![HashSet::new(); ingest.files.len()];
        for sym in &ingest.symbols {
            if let Some(names) = defined.get_mut(sym.file_id as usize) {
                names.insert(sym.name);
            }
        }
        let mut scopes = crate::resolve::LocalScopes::new();
        for binding in &ingest.local_bindings {
            scopes
                .entry((binding.file_id, binding.name))
                .or_default()
                .push((binding.scope_start, binding.scope_end));
        }
        Self {
            defined,
            scopes,
            excused: excused_names(ingest, graph),
            imports: crate::resolve::index_file_imports(ingest, interner),
            definers,
            outside: crate::resolve::index_reexports(ingest, interner),
            named_imports: crate::resolve::index_named_imports(ingest, interner),
        }
    }

    /// True when `from` imports a file other than `target` that defines `name` and does not import
    /// `target`: a bare `name` there is the imported definition.
    fn imports_other_definer(&self, from: u32, target: u32, name: lasso::Spur) -> bool {
        if let Some(files) = self.named_imports.get(&(from, name)) {
            if files.contains(&target) {
                return false;
            }
            let definers = self.definers.get(&name);
            if files
                .iter()
                .any(|file| definers.is_some_and(|defining| defining.contains(file)))
            {
                return true;
            }
        }
        let Some(imports) = self.imports.get(from as usize) else {
            return false;
        };
        !imports.contains(&target)
            && self.definers.get(&name).is_some_and(|files| {
                files
                    .iter()
                    .any(|file| *file != target && imports.contains(file))
            })
    }

    /// True when a bare `name` written at `byte` in `from` can mean the definition in `target`: the
    /// file is `target`, or neither defines the name nor binds it in a scope around `byte`.
    pub(crate) fn reaches_at(&self, from: u32, target: u32, name: lasso::Spur, byte: u32) -> bool {
        from == target
            || !(self.imports_other_definer(from, target, name)
                || self.outside.imports_outside(from, name)
                || self
                    .defined
                    .get(from as usize)
                    .is_some_and(|names| names.contains(&name))
                || self.scopes.get(&(from, name)).is_some_and(|spans| {
                    spans
                        .iter()
                        .any(|&(start, end)| start <= byte && byte < end)
                }))
    }

    /// True when every reference `from` makes to `name` is bound to another definition.
    pub(crate) fn is_excused(&self, from: u32, name: lasso::Spur) -> bool {
        self.excused.contains(&(from, name))
    }
}

/// What can reach a callable without a resolved call edge, gathered once per snapshot.
struct Reachable {
    /// Names some reference uses that no local definition can shadow: qualified, member and
    /// macro-argument references, and every reference in a language that does not shadow by name.
    /// Matched by name, so this is a floor.
    referenced: HashSet<lasso::Spur>,
    /// The same, per language of the reference: where names are trusted, a reference in another language
    /// is not what reaches a symbol.
    referenced_in: HashSet<(crate::domain::Lang, lasso::Spur)>,
    /// Per bare name in a language where a local definition shadows it, the files that mention it.
    bare_in: BareMentions,
    /// Names a reference bound to one definition by import or type evidence. That reaches a free
    /// function only through its target, but a method also through any type that implements it.
    bound: HashSet<(crate::domain::Lang, lasso::Spur)>,
    scope: NameScope,
    /// Files some other file loads with a dynamic `import()`: whatever they export is reached.
    dynamic: DynamicReach,
    /// The name each file exports as its default.
    defaults: HashSet<(u32, lasso::Spur)>,
    /// The interned name `default`.
    default_name: lasso::Spur,
    /// Supertypes per type: the traits it implements and the classes it extends.
    supertypes: HashMap<lasso::Spur, Vec<lasso::Spur>>,
    /// Member names per indexed type, to tell which methods a supertype declares.
    members: HashMap<lasso::Spur, HashSet<lasso::Spur>>,
    /// Trait implementation blocks per file with their trait: `impl Trait for T { .. }`.
    trait_impls: HashMap<u32, Vec<(u32, u32, lasso::Spur)>>,
    /// Types with an implementation record in a file: their trait methods are told by span.
    implemented_in: HashSet<(u32, lasso::Spur)>,
}

impl Reachable {
    fn of(ingest: &IngestResult, graph: &Graph, interner: &Interner) -> Self {
        let mut supertypes = extends_supertypes(ingest);
        let (trait_impls, implemented_in) = implementation_records(ingest, &mut supertypes);
        let refs = split_references(ingest, graph);
        Self {
            referenced: refs.referenced,
            referenced_in: refs.referenced_in,
            bare_in: refs.bare_in,
            bound: refs.bound,
            scope: NameScope::of(ingest, graph, interner),
            dynamic: dynamically_imported_files(ingest, interner),
            defaults: ingest
                .default_exports
                .iter()
                .map(|export| (export.file_id, export.name))
                .collect(),
            default_name: interner.intern("default"),
            supertypes,
            members: members_by_scope(ingest),
            trait_impls,
            implemented_in,
        }
    }

    /// True when some reference can mean `sym`: a name nothing shadows, or a bare mention from its
    /// own file or from a file that does not define the name itself.
    fn mentions(&self, sym: &crate::domain::Symbol) -> bool {
        let trusted = sym.lang.semantics().local_definition_shadows_name();
        let named = if trusted {
            self.referenced_in.contains(&(sym.lang, sym.name))
        } else {
            self.referenced.contains(&sym.name)
        };
        named
            || (sym.scope.is_some() && self.bound.contains(&(sym.lang, sym.name)))
            || self.bare_in.get(&sym.name).is_some_and(|mentions| {
                mentions
                    .iter()
                    .any(|&(file, byte)| self.scope.reaches_at(file, sym.file_id, sym.name, byte))
            })
    }

    /// True when a dynamic `import()` of the symbol's file uses it: by name, as the default export, or because
    /// the module is used opaquely.
    fn loaded_dynamically(&self, sym: &crate::domain::Symbol) -> bool {
        match self.dynamic.get(&sym.file_id) {
            None => false,
            Some(None) => true,
            Some(Some(names)) => {
                names.contains(&sym.name)
                    || (names.contains(&self.default_name)
                        && self.defaults.contains(&(sym.file_id, sym.name)))
            }
        }
    }

    /// A supertype reaches `name` when it lies outside the tree (its members are unknown) or
    /// declares a member of that name.
    fn supertype_declares(&self, supertype: lasso::Spur, name: lasso::Spur) -> bool {
        self.members
            .get(&supertype)
            .is_none_or(|declared| declared.contains(&name))
    }

    /// A member of `scope` reached by dispatch through a supertype. Where the type has an
    /// implementation record in the file, only methods inside a trait implementation count, so
    /// inherent methods stay checked.
    fn dispatches_to(&self, sym: &crate::domain::Symbol, scope: lasso::Spur) -> bool {
        if self.implemented_in.contains(&(sym.file_id, scope)) {
            return self.trait_impls.get(&sym.file_id).is_some_and(|impls| {
                impls.iter().any(|&(start, end, trait_name)| {
                    start <= sym.sig_start_byte
                        && sym.end_byte <= end
                        && self.supertype_declares(trait_name, sym.name)
                })
            });
        }
        self.supertypes
            .get(&scope)
            .is_some_and(|supers| supers.iter().any(|&s| self.supertype_declares(s, sym.name)))
    }
}

type TraitImpls = HashMap<u32, Vec<(u32, u32, lasso::Spur)>>;

fn extends_supertypes(ingest: &IngestResult) -> HashMap<lasso::Spur, Vec<lasso::Spur>> {
    let mut supertypes: HashMap<lasso::Spur, Vec<lasso::Spur>> = HashMap::new();
    for r in &ingest.references {
        if r.role == crate::domain::RefRole::Extends
            && let Some(ty) = r.receiver_type.or(r.qualifier)
        {
            supertypes.entry(ty).or_default().push(r.callee_name);
        }
    }
    supertypes
}

/// Per-file trait implementation spans and the types with an implementation record; trait
/// implementations also add to `supertypes`.
fn implementation_records(
    ingest: &IngestResult,
    supertypes: &mut HashMap<lasso::Spur, Vec<lasso::Spur>>,
) -> (TraitImpls, HashSet<(u32, lasso::Spur)>) {
    let mut trait_impls: TraitImpls = HashMap::new();
    let mut implemented_in = HashSet::new();
    for imp in &ingest.implementations {
        implemented_in.insert((imp.file_id, imp.subject));
        if let Some(trait_name) = imp.trait_name {
            supertypes.entry(imp.subject).or_default().push(trait_name);
            trait_impls.entry(imp.file_id).or_default().push((
                imp.start_byte,
                imp.end_byte,
                trait_name,
            ));
        }
    }
    (trait_impls, implemented_in)
}

fn members_by_scope(ingest: &IngestResult) -> HashMap<lasso::Spur, HashSet<lasso::Spur>> {
    let mut members: HashMap<lasso::Spur, HashSet<lasso::Spur>> = HashMap::new();
    for s in &ingest.symbols {
        if let Some(scope) = s.scope {
            members.entry(scope).or_default().insert(s.name);
        }
    }
    members
}

/// The `(file, name)` pairs where the file has references to the name and every one of them is bound to a
/// definition other than its caller by evidence beyond the name.
fn excused_names(ingest: &IngestResult, graph: &Graph) -> HashSet<(u32, lasso::Spur)> {
    let mut bound = HashSet::new();
    let mut unbound = HashSet::new();
    for (i, r) in ingest.references.iter().enumerate() {
        let key = (r.file_id, r.callee_name);
        if graph.bound_refs.get(i).copied().unwrap_or(false) {
            bound.insert(key);
        } else {
            unbound.insert(key);
        }
    }
    bound.retain(|key| !unbound.contains(key));
    bound
}

/// Per name, the `(file, byte)` positions of its bare mentions.
type BareMentions = HashMap<lasso::Spur, Vec<(u32, u32)>>;

/// Reference names split by how far a name can be trusted to bind.
struct SplitReferences {
    /// Names some reference uses that was not bound to one definition, matched whatever the language: only
    /// a symbol of a language that trusts its names escapes a reference in another.
    referenced: HashSet<lasso::Spur>,
    referenced_in: HashSet<(crate::domain::Lang, lasso::Spur)>,
    /// Per shadowable bare name, the `(file, byte)` positions that mention it.
    bare_in: BareMentions,
    /// Names a reference bound to one definition by import evidence, per language.
    bound: HashSet<(crate::domain::Lang, lasso::Spur)>,
}

/// True when `r` reaches a same-named symbol by its name alone, whatever the symbol's language: its own
/// language does not shadow names, or nothing bound it and no local definition could shadow it.
pub(crate) fn is_name_only_reference(r: &crate::domain::Reference, bound: bool) -> bool {
    !r.lang.semantics().local_definition_shadows_name()
        || (!bound && (r.qualifier.is_some() || r.member_call || r.macro_arg))
}

fn split_references(ingest: &IngestResult, graph: &Graph) -> SplitReferences {
    let mut split = SplitReferences {
        referenced: HashSet::new(),
        referenced_in: HashSet::new(),
        bare_in: BareMentions::new(),
        bound: HashSet::new(),
    };
    for (i, r) in ingest.references.iter().enumerate() {
        let bound = graph.bound_refs.get(i).copied().unwrap_or(false);
        if is_name_only_reference(r, bound) {
            split.referenced.insert(r.callee_name);
            split.referenced_in.insert((r.lang, r.callee_name));
        } else if bound {
            split.bound.insert((r.lang, r.callee_name));
        } else {
            split
                .bare_in
                .entry(r.callee_name)
                .or_default()
                .push((r.file_id, r.start_byte));
        }
    }
    split
}

/// What a dynamic `import("path")` reaches in each indexed file it resolves to: the names it goes on to use,
/// or `None` for every export when any importer uses the module opaquely.
type DynamicReach = HashMap<u32, Option<HashSet<lasso::Spur>>>;

fn dynamically_imported_files(ingest: &IngestResult, interner: &Interner) -> DynamicReach {
    let file_index: HashMap<&str, u32> = ingest
        .files
        .iter()
        .map(|f| (interner.resolve(&f.path), f.id))
        .collect();
    let mut reach = DynamicReach::new();
    for import in &ingest.dynamic_imports {
        let Some(importer) = ingest.files.get(import.file_id as usize) else {
            continue;
        };
        let Some(file) = crate::languages::resolve_import(
            importer.lang,
            interner.resolve(&importer.path),
            interner.resolve(&import.target),
            &file_index,
            &ingest.import_aliases,
        ) else {
            continue;
        };
        let entry = reach.entry(file).or_insert_with(|| Some(HashSet::new()));
        if import.names.is_empty() {
            *entry = None;
        } else if let Some(names) = entry {
            names.extend(import.names.iter().copied());
        }
    }
    reach
}

/// Constructors are reached through their type: `constructor`, `__init__`, `__new__`, or a method
/// named after its type.
fn is_constructor(name: &str, scope: Option<&str>) -> bool {
    matches!(name, "constructor" | "__init__" | "__new__")
        || scope.is_some_and(|sc| sc.rsplit("::").next() == Some(name))
}

/// A function or method with a body that nothing references, outside headers and tests, that is
/// not an entrypoint, a constructor, a method of a type that implements or extends another, or a
/// method with no enclosing type (an object-literal member).
fn is_unreferenced_callable(
    sym: &crate::domain::Symbol,
    path: &str,
    graph: &Graph,
    interner: &Interner,
    reachable: &Reachable,
) -> bool {
    let semantics = sym.lang.semantics();
    let name = &interner[sym.name];
    let scope = sym.scope.map(|sc| &interner[sc]);
    let is_dunder = name.len() > 4 && name.starts_with("__") && name.ends_with("__");
    let method_reached = is_dunder
        || match sym.scope {
            None => sym.kind == SymKind::Method,
            Some(sc) => reachable.dispatches_to(sym, sc),
        };
    matches!(sym.kind, SymKind::Function | SymKind::Method)
        && sym.sig_end_byte < sym.end_byte
        && graph.in_degree(sym.id) == 0
        && !reachable.mentions(sym)
        && !(sym.scope.is_none() && reachable.loaded_dynamically(sym))
        && !method_reached
        && !sym.registered
        && !is_constructor(name, scope)
        && !semantics.is_entrypoint_symbol(name, scope, sym.kind, path)
        && !semantics.is_header_file(path)
        && !crate::domain::test_path::is_test_path(path)
}

/// Compute a quality snapshot from an ingested repository index.
#[must_use]
pub fn compute_snapshot(
    ingest: &IngestResult,
    graph: &Graph,
    interner: &Interner,
    head_sha: &str,
) -> QualitySnapshot {
    let mut snap = QualitySnapshot {
        head_sha: head_sha.to_string(),
        dirty: false,
        absorbed: 0,
        ..Default::default()
    };

    let reachable = Reachable::of(ingest, graph, interner);
    for sym in &ingest.symbols {
        if sym.kind == SymKind::Section || sym.kind == SymKind::ModuleScope {
            continue;
        }

        let name = &interner[sym.name];
        let path = ingest.sym_file_path(sym, interner);
        let scope = sym.scope.map(|sc| &interner[sc]);
        let key = symbol_canonical_key(name, path, scope);

        snap.line_by_sym
            .entry(key.clone())
            .and_modify(|v| *v = (*v).min(sym.line))
            .or_insert(sym.line);
        snap.ccx_by_sym
            .entry(key.clone())
            .and_modify(|v| *v = (*v).max(sym.ccx))
            .or_insert(sym.ccx);

        snap.cx_by_sym
            .entry(key.clone())
            .and_modify(|v| *v = (*v).max(sym.cx))
            .or_insert(sym.cx);

        snap.loc_by_sym
            .entry(key.clone())
            .and_modify(|v| *v = (*v).max(sym.loc))
            .or_insert(sym.loc);

        snap.nest_by_sym
            .entry(key.clone())
            .and_modify(|v| *v = (*v).max(sym.max_nest))
            .or_insert(sym.max_nest);

        snap.params_by_sym
            .entry(key.clone())
            .and_modify(|v| *v = (*v).max(crate::gate::contract::declared_params(sym.params)))
            .or_insert(crate::gate::contract::declared_params(sym.params));

        if is_unreferenced_callable(sym, path, graph, interner, &reachable) {
            snap.dead_symbols.insert(key.clone());
        }

        if sym.lang.semantics().is_header_file(path) {
            snap.public_api.insert(key);
        }
    }

    snap
}

/// Serialize snapshot to standard line-oriented text format.
#[must_use]
pub fn serialize_snapshot_to_string(s: &QualitySnapshot) -> String {
    let mut out = String::new();
    out.push_str("# ripwire-rs quality baseline v1 — do not hand-edit\n");
    if !s.head_sha.is_empty() {
        out.push_str(&format!("head {}\n", s.head_sha));
    }
    if s.dirty {
        out.push_str("dirty 1\n");
        out.push_str(&format!("absorbed {}\n", s.absorbed));
    }

    let mut ccx_keys: Vec<_> = s.ccx_by_sym.keys().collect();
    ccx_keys.sort_unstable();
    for k in ccx_keys {
        out.push_str(&format!("ccx {} {}\n", k, s.ccx_by_sym[k]));
    }

    let mut cx_keys: Vec<_> = s.cx_by_sym.keys().collect();
    cx_keys.sort_unstable();
    for k in cx_keys {
        out.push_str(&format!("cx {} {}\n", k, s.cx_by_sym[k]));
    }

    let mut loc_keys: Vec<_> = s.loc_by_sym.keys().collect();
    loc_keys.sort_unstable();
    for k in loc_keys {
        out.push_str(&format!("loc {} {}\n", k, s.loc_by_sym[k]));
    }

    let mut nest_keys: Vec<_> = s.nest_by_sym.keys().collect();
    nest_keys.sort_unstable();
    for k in nest_keys {
        out.push_str(&format!("nest {} {}\n", k, s.nest_by_sym[k]));
    }

    let mut param_keys: Vec<_> = s.params_by_sym.keys().collect();
    param_keys.sort_unstable();
    for k in param_keys {
        out.push_str(&format!("params {} {}\n", k, s.params_by_sym[k]));
    }

    let mut dead: Vec<_> = s.dead_symbols.iter().collect();
    dead.sort_unstable();
    for k in dead {
        out.push_str(&format!("dead {k}\n"));
    }

    let mut pub_api: Vec<_> = s.public_api.iter().collect();
    pub_api.sort_unstable();
    for k in pub_api {
        out.push_str(&format!("public {k}\n"));
    }

    out
}

fn parse_metric_pair<T: std::str::FromStr>(
    parts: &mut std::str::SplitWhitespace<'_>,
    map: &mut HashMap<String, T>,
) {
    if let (Some(k), Some(v)) = (parts.next(), parts.next().and_then(|v| v.parse().ok())) {
        map.insert(k.to_string(), v);
    }
}

fn parse_line_record(line: &str, snap: &mut QualitySnapshot) {
    let mut parts = line.split_whitespace();
    let Some(tag) = parts.next() else {
        return;
    };
    match tag {
        "head" => snap.head_sha = parts.next().unwrap_or("").to_string(),
        "dirty" => snap.dirty = true,
        "absorbed" => snap.absorbed = parts.next().and_then(|v| v.parse().ok()).unwrap_or(0),
        "ccx" => parse_metric_pair(&mut parts, &mut snap.ccx_by_sym),
        "cx" => parse_metric_pair(&mut parts, &mut snap.cx_by_sym),
        "loc" => parse_metric_pair(&mut parts, &mut snap.loc_by_sym),
        "nest" => parse_metric_pair(&mut parts, &mut snap.nest_by_sym),
        "params" => parse_metric_pair(&mut parts, &mut snap.params_by_sym),
        "dead" => {
            if let Some(k) = parts.next() {
                snap.dead_symbols.insert(k.to_string());
            }
        }
        "public" => {
            if let Some(k) = parts.next() {
                snap.public_api.insert(k.to_string());
            }
        }
        _ => {}
    }
}

/// Parse snapshot from standard line-oriented text format.
#[must_use]
pub fn parse_snapshot_from_str(content: &str) -> QualitySnapshot {
    let mut snap = QualitySnapshot::default();
    for line in content.lines() {
        let trimmed = line.trim();
        if trimmed.starts_with('#') || trimmed.is_empty() {
            continue;
        }
        parse_line_record(trimmed, &mut snap);
    }
    snap
}

/// Write quality baseline file atomically to disk.
pub fn write_baseline_file(snap: &QualitySnapshot, path: &Path) -> io::Result<()> {
    let content = serialize_snapshot_to_string(snap);
    let tmp_path = path.with_extension("tmp");
    let mut f = fs::File::create(&tmp_path)?;
    f.write_all(content.as_bytes())?;
    f.sync_all()?;
    fs::rename(tmp_path, path)
}

/// Read quality baseline file from disk.
pub fn read_baseline_file(path: &Path) -> io::Result<QualitySnapshot> {
    let content = fs::read_to_string(path)?;
    Ok(parse_snapshot_from_str(&content))
}
