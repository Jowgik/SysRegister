//! The mutant list, generated from the code: syn parses every source file of a package, and each guard or comparison found is one
//! typed change at a file and line. Nothing is kept by hand, so a guard added tomorrow is a mutant tomorrow.
//!
//! Two changes, both of bar 13's "every guard removed in turn":
//!   a guard (an `if` with no `else` whose block returns) removed: its condition becomes `false && (condition)`, so the
//!   refusal never fires and the condition is never evaluated;
//!   a comparison flipped: `==` becomes `!=` and `!=` becomes `==`.
//! Code under `#[test]` or `#[cfg(test)]` is not mutated.

use std::fmt;
use std::fs;
use std::path::{Path, PathBuf};

use proc_macro2::{LineColumn, TokenStream, TokenTree};
use support::failure::Failure;
use syn::visit::{self, Visit};
use syn::{Attribute, BinOp, Block, Expr, ExprBinary, ExprClosure, ExprIf, ExprLet, ExprReturn, ImplItemFn, ItemFn, ItemMod, Meta};

/// The comparison a flip starts from.
#[derive(Debug, Clone)]
pub(crate) enum Comparison {
    Equal,
    NotEqual,
}

/// What one mutant changes.
#[derive(Debug, Clone)]
pub(crate) enum Change {
    GuardRemoved,
    ComparisonFlipped(Comparison),
}

impl Change {
    /// The text that takes the place of `held`. A removed guard keeps its condition behind `false &&`, never evaluated, so the
    /// names and types it alone gives still build: the guard never fires and the mutant compiles.
    fn replacement(self, held: &str) -> String {
        match self {
            Self::GuardRemoved => format!(" false && ({held}) "),
            Self::ComparisonFlipped(Comparison::Equal) => String::from("!="),
            Self::ComparisonFlipped(Comparison::NotEqual) => String::from("=="),
        }
    }
}

impl fmt::Display for Change {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::GuardRemoved => write!(out, "guard removed"),
            Self::ComparisonFlipped(Comparison::Equal) => write!(out, "== flipped to !="),
            Self::ComparisonFlipped(Comparison::NotEqual) => write!(out, "!= flipped to =="),
        }
    }
}

/// One mutant: a change at a byte range of one file, reported as `file:line`.
#[derive(Debug)]
pub(crate) struct Mutant {
    /// Relative to the workspace root.
    pub(crate) file: PathBuf,
    pub(crate) line: usize,
    pub(crate) change: Change,
    start: usize,
    end: usize,
    /// The text the range held when the mutant was generated; the change is refused if the file now holds other text there.
    original: String,
}

impl Mutant {
    /// The source with this one change made.
    pub(crate) fn apply(&self, source: &str) -> Result<String, Failure> {
        let before = source.get(..self.start).ok_or_else(|| self.stale())?;
        let held = source.get(self.start..self.end).ok_or_else(|| self.stale())?;
        let after = source.get(self.end..).ok_or_else(|| self.stale())?;
        if held != self.original {
            return Err(self.stale());
        }
        Ok(format!("{before}{}{after}", self.change.clone().replacement(held)))
    }

    #[track_caller]
    fn stale(&self) -> Failure {
        Failure::missing("text the mutant was made from, at its file and line", &(&self.file, self.line, &self.original))
    }
}

impl fmt::Display for Mutant {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(out, "{}:{} | {}", self.file.display(), self.line, self.change)
    }
}

/// Byte offsets of line starts, to turn syn's line and column into a position in the text.
struct Lines<'a> {
    text: &'a str,
    starts: Vec<usize>,
}

impl<'a> Lines<'a> {
    fn new(text: &'a str) -> Result<Self, Failure> {
        let mut starts = vec![0_usize];
        let mut at = 0_usize;
        for piece in text.split_inclusive('\n') {
            at = at.checked_add(piece.len()).ok_or_else(|| Failure::overflow("the offset of a line's start"))?;
            starts.push(at);
        }
        Ok(Self { text, starts })
    }

    fn offset(&self, at: LineColumn) -> Result<usize, Failure> {
        let row = at.line.checked_sub(1).ok_or_else(|| Failure::missing("line of this number, counted from 1", &at))?;
        let start = *self.starts.get(row).ok_or_else(|| Failure::missing("line of this number in the text", &at))?;
        let line = self.text.get(start..).ok_or_else(|| Failure::missing("character at the start of this line", &at))?;
        let (inside, _) = line.char_indices().nth(at.column).ok_or_else(|| Failure::missing("column of this number in the text", &at))?;
        start.checked_add(inside).ok_or_else(|| Failure::overflow("the offset of a column"))
    }
}

/// True when an attribute list marks its item as test code: `#[test]` or a `#[cfg(..)]` naming `test` without `not`.
fn is_test(attrs: &[Attribute]) -> bool {
    attrs.iter().any(|attr| match &attr.meta {
        Meta::Path(path) => path.is_ident("test"),
        Meta::List(list) => list.path.is_ident("cfg") && names_test(&list.tokens),
        Meta::NameValue(_) => false,
    })
}

fn names_test(tokens: &TokenStream) -> bool {
    let mut found = false;
    let mut negated = false;
    for tree in tokens.clone() {
        match tree {
            TokenTree::Ident(ident) => {
                if ident == "test" {
                    found = true;
                }
                if ident == "not" {
                    negated = true;
                }
            }
            TokenTree::Group(group) => {
                if names_test(&group.stream()) {
                    found = true;
                }
            }
            TokenTree::Punct(_) | TokenTree::Literal(_) => {}
        }
    }
    found && !negated
}

/// Finds a `return` in a block, not looking inside a closure (its return leaves the closure only).
struct ReturnFinder {
    found: bool,
}

impl<'ast> Visit<'ast> for ReturnFinder {
    fn visit_expr_return(&mut self, _node: &'ast ExprReturn) {
        self.found = true;
    }

    fn visit_expr_closure(&mut self, _node: &'ast ExprClosure) {}
}

/// Finds a `let` inside a condition: removing such a guard would drop the names its block uses.
struct LetFinder {
    found: bool,
}

impl<'ast> Visit<'ast> for LetFinder {
    fn visit_expr_let(&mut self, _node: &'ast ExprLet) {
        self.found = true;
    }
}

fn returns(block: &Block) -> bool {
    let mut finder = ReturnFinder { found: false };
    finder.visit_block(block);
    finder.found
}

fn binds(cond: &Expr) -> bool {
    let mut finder = LetFinder { found: false };
    finder.visit_expr(cond);
    finder.found
}

struct Finder<'a> {
    file: &'a Path,
    source: &'a str,
    lines: Lines<'a>,
    found: Vec<Mutant>,
    failures: Vec<Failure>,
}

impl Finder<'_> {
    fn add(&mut self, change: Change, line: usize, from: LineColumn, to: LineColumn) {
        let range = self.lines.offset(from).and_then(|start| self.lines.offset(to).map(|end| (start, end)));
        match range {
            Ok((start, end)) => match self.source.get(start..end) {
                Some(original) => self.found.push(Mutant { file: self.file.to_path_buf(), line, change, start, end, original: original.to_owned() }),
                None => self.failures.push(Failure::missing("text between two character boundaries", &(start, end)).within(&(self.file, line))),
            },
            Err(why) => self.failures.push(why.within(&(self.file, line))),
        }
    }
}

impl<'ast> Visit<'ast> for Finder<'_> {
    fn visit_item_mod(&mut self, node: &'ast ItemMod) {
        if !is_test(&node.attrs) {
            visit::visit_item_mod(self, node);
        }
    }

    fn visit_item_fn(&mut self, node: &'ast ItemFn) {
        if !is_test(&node.attrs) {
            visit::visit_item_fn(self, node);
        }
    }

    fn visit_impl_item_fn(&mut self, node: &'ast ImplItemFn) {
        if !is_test(&node.attrs) {
            visit::visit_impl_item_fn(self, node);
        }
    }

    fn visit_expr_if(&mut self, node: &'ast ExprIf) {
        if node.else_branch.is_none() && !binds(&node.cond) && returns(&node.then_branch) {
            let after_if = node.if_token.span.end();
            let at_brace = node.then_branch.brace_token.span.open().start();
            self.add(Change::GuardRemoved, node.if_token.span.start().line, after_if, at_brace);
        }
        visit::visit_expr_if(self, node);
    }

    fn visit_expr_binary(&mut self, node: &'ast ExprBinary) {
        if let BinOp::Eq(token) = &node.op {
            let [first, second] = token.spans;
            self.add(Change::ComparisonFlipped(Comparison::Equal), first.start().line, first.start(), second.end());
        } else if let BinOp::Ne(token) = &node.op {
            let [first, second] = token.spans;
            self.add(Change::ComparisonFlipped(Comparison::NotEqual), first.start().line, first.start(), second.end());
        }
        visit::visit_expr_binary(self, node);
    }
}

/// Every mutant of one source file; `file` is the name it is reported under.
fn in_source(file: &Path, source: &str) -> Result<Vec<Mutant>, Failure> {
    let parsed = syn::parse_file(source).map_err(|why| Failure::unparsed(file, why))?;
    let mut finder = Finder { file, source, lines: Lines::new(source)?, found: Vec::new(), failures: Vec::new() };
    finder.visit_file(&parsed);
    match finder.failures.into_iter().next() {
        Some(why) => Err(why),
        None => Ok(finder.found),
    }
}

fn rust_files(dir: &Path, found: &mut Vec<PathBuf>) -> Result<(), Failure> {
    let entries = fs::read_dir(dir).map_err(|why| Failure::file(dir, why))?;
    for entry in entries {
        let path = entry.map_err(|why| Failure::file(dir, why))?.path();
        if path.is_dir() {
            rust_files(&path, found)?;
        } else if path.extension().is_some_and(|e| e == "rs") {
            found.push(path);
        }
    }
    Ok(())
}

/// Every mutant of every source file under the folder of each root file, in file then line order. `root` is the workspace root
/// the files are reported relative to.
pub(crate) fn of_roots(root: &Path, roots: &[PathBuf]) -> Result<Vec<Mutant>, Failure> {
    let mut files: Vec<PathBuf> = Vec::new();
    for entry in roots {
        let dir = entry.parent().ok_or_else(|| Failure::missing("folder of this root file", entry))?;
        rust_files(dir, &mut files)?;
    }
    files.sort();
    files.dedup();
    let mut mutants: Vec<Mutant> = Vec::new();
    for path in &files {
        let source = fs::read_to_string(path).map_err(|why| Failure::file(path, why))?;
        let shown = path.strip_prefix(root).map_err(|_not_under| Failure::outside(path, root))?;
        let mut found = in_source(shown, &source)?;
        found.sort_by_key(|m| (m.line, m.start));
        mutants.append(&mut found);
    }
    Ok(mutants)
}
