use super::detector::{CloneGroup, CloneIdiom, CloneSource, load_clone_file_bytes};
use crate::domain::{IngestResult, Interner, Lang, Symbol};
use crate::ingest::identifiers::parse_file_tree;
use crate::languages::common::reads::named_child_of_kind;
use std::collections::HashMap;
use tree_sitter::{Node, Tree};

struct CloneSyntax<'a> {
    ingest: &'a IngestResult,
    interner: &'a Interner,
    source: CloneSource<'a>,
    files: HashMap<u32, Option<(Vec<u8>, Tree)>>,
}

impl CloneSyntax<'_> {
    fn file(&mut self, sym: &Symbol) -> Option<&(Vec<u8>, Tree)> {
        self.files
            .entry(sym.file_id)
            .or_insert_with(|| {
                let path = self.ingest.file_path(sym.file_id, self.interner);
                let bytes = load_clone_file_bytes(path, self.source)?;
                let tree = parse_file_tree(sym.lang, path, &bytes)?;
                Some((bytes, tree))
            })
            .as_ref()
    }
}

pub(super) fn refine_clone_groups(
    groups: &mut Vec<CloneGroup>,
    ingest: &IngestResult,
    interner: &Interner,
    source: CloneSource<'_>,
) {
    let mut syntax = CloneSyntax {
        ingest,
        interner,
        source,
        files: HashMap::new(),
    };
    groups.retain_mut(|group| {
        let members = || group.members.iter().map(|&id| &ingest.symbols[id as usize]);
        if group.idiom == CloneIdiom::GuardedCall
            && !members().all(|sym| {
                syntax
                    .file(sym)
                    .is_some_and(|(_, tree)| guarded_statement(tree.root_node(), sym).is_some())
            })
        {
            group.idiom = CloneIdiom::None;
        }
        let first = &ingest.symbols[group.members[0] as usize];
        !members().all(|sym| sym.lang == Lang::Sql && sym.name == first.name)
            || !is_sql_redefinition(members(), &mut syntax)
    });
}

fn is_sql_redefinition<'a>(
    members: impl Iterator<Item = &'a Symbol>,
    syntax: &mut CloneSyntax<'_>,
) -> bool {
    let mut signature = None;
    let mut saw_create = false;
    for sym in members {
        let Some((bytes, tree)) = syntax.file(sym) else {
            return false;
        };
        let Some((key, replace)) = sql_function_key(tree.root_node(), sym, bytes) else {
            return false;
        };
        if (!replace && std::mem::replace(&mut saw_create, true))
            || signature.get_or_insert_with(|| key.to_vec()).as_slice() != key
        {
            return false;
        }
    }
    true
}

fn sql_function_key<'a>(root: Node<'_>, sym: &Symbol, bytes: &'a [u8]) -> Option<(&'a [u8], bool)> {
    let function =
        root.descendant_for_byte_range(sym.sig_start_byte as usize, sym.end_byte as usize)?;
    if function.kind() != "create_function" {
        return None;
    }
    let name = named_child_of_kind(function, "object_reference")?;
    let args = named_child_of_kind(function, "function_arguments")?;
    name.child_by_field_name("schema")?;
    if name.has_error() || args.has_error() || has_unqualified_type(args) {
        return None;
    }
    // Exact argument spelling is conservative when aliases, defaults, or type syntax differ.
    let signature = bytes.get(name.start_byte()..args.end_byte())?;
    let replace = named_child_of_kind(function, "keyword_replace").is_some();
    Some((signature, replace))
}

fn has_unqualified_type(node: Node<'_>) -> bool {
    if node.kind() == "object_reference" {
        return node.child_by_field_name("schema").is_none();
    }
    let mut cursor = node.walk();
    node.named_children(&mut cursor).any(has_unqualified_type)
}

fn only_statement(block: Node<'_>) -> Option<Node<'_>> {
    let mut cursor = block.walk();
    let mut children = block.named_children(&mut cursor).filter(|n| !n.is_extra());
    let first = children.next()?;
    children.next().is_none().then_some(first)
}

fn is_block(node: Node<'_>) -> bool {
    matches!(
        node.kind(),
        "block" | "statement_block" | "compound_statement"
    )
}

fn is_simple_statement(node: Node<'_>) -> bool {
    matches!(
        node.kind(),
        "expression_statement"
            | "return_statement"
            | "throw_statement"
            | "raise_statement"
            | "pass_statement"
    )
}

pub(crate) fn guarded_statement<'t>(root: Node<'t>, sym: &Symbol) -> Option<Node<'t>> {
    let start = sym.sig_end_byte as usize;
    let end = sym.end_byte as usize;
    let node = root.descendant_for_byte_range(start, end)?;
    let block = std::iter::successors(Some(node), Node::parent)
        .take_while(|n| n.start_byte() == start && n.end_byte() == end)
        .find_map(|n| match n.kind() {
            "function_body" => named_child_of_kind(n, "block"),
            _ => is_block(n).then_some(n),
        })?;
    let guarded = only_statement(block)?;
    if guarded.kind() != "try_statement" || guarded.has_error() {
        return None;
    }
    let mut cursor = guarded.walk();
    let mut parts = guarded
        .named_children(&mut cursor)
        .filter(|n| !n.is_extra());
    let body = parts.next().filter(|&n| is_block(n))?;
    let handler = parts.next()?;
    let recovery = match (sym.lang, handler.kind()) {
        (Lang::Dart, "catch_clause") => parts.next().filter(|&n| is_block(n))?,
        (_, "except_clause" | "catch_clause") => {
            let mut handler_cursor = handler.walk();
            handler
                .named_children(&mut handler_cursor)
                .find(|&n| is_block(n))?
        }
        _ => return None,
    };
    if parts.next().is_some() || !is_simple_statement(only_statement(recovery)?) {
        return None;
    }
    only_statement(body).filter(|&n| is_simple_statement(n))
}
