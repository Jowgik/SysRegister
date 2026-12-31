//! Ban 21, no dropped failure (docs/founder-rulings.md, 2026-12-23): no `if let Ok(..)` with no `else` and no `while let Ok(..)` stands
//! in the workspace, main code or test: each takes the value and drops the failure unseen. The check parses each source file with syn,
//! as ban 18 does, and names `file:line` of each. A `let Ok(..) = .. else` passes, and so does a `match` and an `if let Ok(..)` with an
//! `else`: each has a place for the failure. syn keeps a macro's body as tokens, so an `if` or a `while` written there is read from them.

use crate::{Shape, Site, member_files, rust_files};
use proc_macro2::{Delimiter, TokenStream, TokenTree};
use std::fs;
use std::path::{Path, PathBuf};
use support::failure::Failure;
use syn::visit::{self, Visit};
use syn::{BinOp, Expr, ExprIf, ExprWhile, Pat};

/// Every such `if` and `while` of one source file.
struct Dropped<'a> {
    file: &'a str,
    sites: Vec<Site>,
}

/// Whether `pattern` is `Ok(..)`, behind a reference, in parentheses, under a name or as one of several.
fn is_ok(pattern: &Pat) -> bool {
    if let Pat::TupleStruct(held) = pattern {
        held.path.segments.last().is_some_and(|named| named.ident == "Ok")
    } else if let Pat::Reference(held) = pattern {
        is_ok(&held.pat)
    } else if let Pat::Paren(held) = pattern {
        is_ok(&held.pat)
    } else if let Pat::Or(held) = pattern {
        held.cases.iter().any(is_ok)
    } else if let Pat::Ident(held) = pattern {
        held.subpat.as_ref().is_some_and(|(_at, named)| is_ok(named))
    } else {
        false
    }
}

/// Whether the condition holds a `let Ok(..)`, alone or joined to others by `&&`.
fn takes_ok(condition: &Expr) -> bool {
    if let Expr::Let(asked) = condition {
        is_ok(&asked.pat)
    } else if let Expr::Binary(joined) = condition {
        matches!(joined.op, BinOp::And(_)) && (takes_ok(&joined.left) || takes_ok(&joined.right))
    } else {
        false
    }
}

/// Whether the tokens of a condition hold a `let` whose pattern names `Ok(..)` before its `=`.
fn names_ok(condition: &[TokenTree]) -> bool {
    let mut in_pattern = false;
    let mut rest = condition;
    while let [head, tail @ ..] = rest {
        match head {
            TokenTree::Ident(word) if word == "let" => in_pattern = true,
            TokenTree::Ident(word) if in_pattern && word == "Ok" => {
                if let [TokenTree::Group(held), ..] = tail
                    && held.delimiter() == Delimiter::Parenthesis
                {
                    return true;
                }
            }
            TokenTree::Punct(mark) if mark.as_char() == '=' => in_pattern = false,
            TokenTree::Ident(_) | TokenTree::Punct(_) | TokenTree::Literal(_) | TokenTree::Group(_) => {}
        }
        rest = tail;
    }
    false
}

/// The condition at the head of `at`, up to its block, and what follows the block. A match arm's guard has none: its `=>` comes first.
fn condition(at: &[TokenTree]) -> Option<(&[TokenTree], &[TokenTree])> {
    let mut length = 0_usize;
    let mut rest = at;
    while let [head, tail @ ..] = rest {
        if let TokenTree::Group(block) = head
            && block.delimiter() == Delimiter::Brace
        {
            return at.get(..length).map(|asked| (asked, tail));
        }
        if let [TokenTree::Punct(first), TokenTree::Punct(second), ..] = rest
            && first.as_char() == '='
            && second.as_char() == '>'
        {
            return None;
        }
        length = length.checked_add(1)?;
        rest = tail;
    }
    None
}

impl Dropped<'_> {
    fn push(&mut self, line: usize, name: &str) {
        self.sites.push(Site { file: self.file.to_string(), line, name: name.to_string(), shape: Shape::DroppedFailure });
    }

    /// Every such `if` and `while` written in `tokens`, a macro's body.
    fn written_in(&mut self, tokens: TokenStream) {
        let trees: Vec<TokenTree> = tokens.into_iter().collect();
        let mut rest = trees.as_slice();
        while let [head, tail @ ..] = rest {
            match head {
                TokenTree::Group(group) => self.written_in(group.stream()),
                TokenTree::Ident(word) if word == "if" || word == "while" => {
                    if let Some((asked, after)) = condition(tail)
                        && names_ok(asked)
                    {
                        let answered = matches!(after, [TokenTree::Ident(next), ..] if next == "else");
                        if word == "while" {
                            self.push(word.span().start().line, "while let Ok");
                        } else if !answered {
                            self.push(word.span().start().line, "if let Ok");
                        }
                    }
                }
                TokenTree::Ident(_) | TokenTree::Punct(_) | TokenTree::Literal(_) => {}
            }
            rest = tail;
        }
    }
}

impl<'ast> Visit<'ast> for Dropped<'_> {
    fn visit_expr_if(&mut self, node: &'ast ExprIf) {
        if node.else_branch.is_none() && takes_ok(&node.cond) {
            self.push(node.if_token.span.start().line, "if let Ok");
        }
        visit::visit_expr_if(self, node);
    }

    fn visit_expr_while(&mut self, node: &'ast ExprWhile) {
        if takes_ok(&node.cond) {
            self.push(node.while_token.span.start().line, "while let Ok");
        }
        visit::visit_expr_while(self, node);
    }

    fn visit_macro(&mut self, node: &'ast syn::Macro) {
        self.written_in(node.tokens.clone());
        visit::visit_macro(self, node);
    }
}

/// Every `if let Ok(..)` with no `else` and every `while let Ok(..)` in one source text, in line order; `file` is the name shown.
///
/// # Errors
/// The source does not parse.
pub fn dropped_failures_in_source(file: &str, source: &str) -> Result<Vec<Site>, Failure> {
    let parsed = syn::parse_file(source).map_err(|why| Failure::unparsed(Path::new(file), why))?;
    let mut dropped = Dropped { file, sites: Vec::new() };
    dropped.visit_file(&parsed);
    dropped.sites.sort_by_key(|site| site.line);
    Ok(dropped.sites)
}

fn dropped_failures_in_files(files: Vec<PathBuf>, shown_from: &Path) -> Result<Vec<Site>, Failure> {
    let mut sites = Vec::new();
    for path in files {
        let source = fs::read_to_string(&path).map_err(|why| Failure::file(&path, why))?;
        let shown = path.strip_prefix(shown_from).map_err(|_not_under| Failure::outside(&path, shown_from))?;
        sites.extend(dropped_failures_in_source(&shown.display().to_string(), &source)?);
    }
    Ok(sites)
}

/// Every such site in every `.rs` file under `dir`, in file order; files are shown relative to `shown_from`.
///
/// # Errors
/// A folder or a file cannot be read, a file is not under `shown_from`, or a source does not parse.
pub fn dropped_failures_in_dir(dir: &Path, shown_from: &Path) -> Result<Vec<Site>, Failure> {
    let mut files = Vec::new();
    rust_files(dir, &mut files)?;
    files.sort();
    dropped_failures_in_files(files, shown_from)
}

/// Every such site in every file of every member crate of the workspace at `root` (`member_files`).
///
/// # Errors
/// `root` cannot be resolved, the member files cannot be listed, a file cannot be read, or a source does not parse.
pub fn dropped_failures_in_workspace(root: &Path) -> Result<Vec<Site>, Failure> {
    let whole = fs::canonicalize(root).map_err(|why| Failure::file(root, why))?;
    dropped_failures_in_files(member_files(&whole)?, &whole)
}
