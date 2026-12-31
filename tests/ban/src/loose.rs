//! Ban 20, no text failure (docs/founder-rulings.md, 2026-12-23): no function or method of the workspace, main code or test, returns
//! `Result<_, String>`, whose failure no type names. The check parses each source file with syn, as ban 18 does, and names `file:line` of
//! every such function. The whole return type is read, so a future or an option of such a result is caught as the result itself is.
//! syn keeps a macro's body as tokens, so each `fn` written there is parsed from them: a function a macro makes is held too.

use crate::{Shape, Site, member_files, rust_files};
use proc_macro2::{Group, TokenStream, TokenTree};
use std::fs;
use std::path::{Path, PathBuf};
use support::failure::Failure;
use syn::visit::{self, Visit};
use syn::{GenericArgument, PathArguments, ReturnType, Signature, Type};

/// Whether a type holds a `Result` whose second type is `String`, whatever path names either.
struct TextResult {
    found: bool,
}

impl<'ast> Visit<'ast> for TextResult {
    fn visit_path(&mut self, node: &'ast syn::Path) {
        if let Some(last) = node.segments.last()
            && last.ident == "Result"
            && let PathArguments::AngleBracketed(arguments) = &last.arguments
        {
            let mut types = arguments.args.iter().filter_map(|argument| if let GenericArgument::Type(held) = argument { Some(held) } else { None });
            if let (Some(_made), Some(Type::Path(failure))) = (types.next(), types.next())
                && failure.path.segments.last().is_some_and(|named| named.ident == "String")
            {
                self.found = true;
            }
        }
        visit::visit_path(self, node);
    }
}

/// Every function of one source file whose return type holds such a result.
struct Returns<'a> {
    file: &'a str,
    sites: Vec<Site>,
    failure: Option<Failure>,
}

impl Returns<'_> {
    fn judge(&mut self, signature: &Signature) {
        let ReturnType::Type(_arrow, returned) = &signature.output else {
            return;
        };
        let mut text = TextResult { found: false };
        text.visit_type(returned);
        if text.found {
            let name = &signature.ident;
            self.sites.push(Site { file: self.file.to_string(), line: name.span().start().line, name: name.to_string(), shape: Shape::TextFailure });
        }
    }

    /// Every function written in `tokens`, a macro's body with no `$` in it: from its `fn` to its body or its `;`.
    fn written_in(&mut self, tokens: TokenStream) {
        let trees: Vec<TokenTree> = tokens.into_iter().collect();
        let mut rest = trees.as_slice();
        while let [head, tail @ ..] = rest {
            if let TokenTree::Group(group) = head {
                self.written_in(group.stream());
            }
            if let [TokenTree::Ident(word), TokenTree::Ident(name), ..] = rest
                && word == "fn"
            {
                let signature = rest.iter().take_while(|tree| !ends_a_signature(tree)).cloned().collect();
                match syn::parse2::<Signature>(signature) {
                    Ok(parsed) => self.judge(&parsed),
                    Err(why) => self.failure = Some(Failure::unparsed(Path::new(self.file), why).within(&("a function written in a macro", name.to_string(), name.span().start().line))),
                }
            }
            rest = tail;
        }
    }
}

fn ends_a_signature(tree: &TokenTree) -> bool {
    match tree {
        TokenTree::Group(group) => group.delimiter() == proc_macro2::Delimiter::Brace,
        TokenTree::Punct(mark) => mark.as_char() == ';',
        TokenTree::Ident(_) | TokenTree::Literal(_) => false,
    }
}

/// `tokens` with no `$`, so a macro's variable reads as the name it stands for and its body parses as Rust.
fn without_dollars(tokens: TokenStream) -> TokenStream {
    tokens
        .into_iter()
        .filter(|tree| !matches!(tree, TokenTree::Punct(mark) if mark.as_char() == '$'))
        .map(|tree| match tree {
            TokenTree::Group(group) => {
                let mut kept = Group::new(group.delimiter(), without_dollars(group.stream()));
                kept.set_span(group.span());
                TokenTree::Group(kept)
            }
            TokenTree::Ident(_) | TokenTree::Punct(_) | TokenTree::Literal(_) => tree,
        })
        .collect()
}

impl<'ast> Visit<'ast> for Returns<'_> {
    fn visit_signature(&mut self, node: &'ast Signature) {
        self.judge(node);
        visit::visit_signature(self, node);
    }

    fn visit_macro(&mut self, node: &'ast syn::Macro) {
        self.written_in(without_dollars(node.tokens.clone()));
        visit::visit_macro(self, node);
    }
}

/// Every function that returns `Result<_, String>` in one source text, in line order; `file` is the name shown for it.
///
/// # Errors
/// The source does not parse, or a function a macro writes does not read.
pub fn text_failures_in_source(file: &str, source: &str) -> Result<Vec<Site>, Failure> {
    let parsed = syn::parse_file(source).map_err(|why| Failure::unparsed(Path::new(file), why))?;
    let mut returns = Returns { file, sites: Vec::new(), failure: None };
    returns.visit_file(&parsed);
    if let Some(failure) = returns.failure {
        Err(failure)
    } else {
        returns.sites.sort_by_key(|site| site.line);
        Ok(returns.sites)
    }
}

fn text_failures_in_files(files: Vec<PathBuf>, shown_from: &Path) -> Result<Vec<Site>, Failure> {
    let mut sites = Vec::new();
    for path in files {
        let source = fs::read_to_string(&path).map_err(|why| Failure::file(&path, why))?;
        let shown = path.strip_prefix(shown_from).map_err(|_not_under| Failure::outside(&path, shown_from))?;
        sites.extend(text_failures_in_source(&shown.display().to_string(), &source)?);
    }
    Ok(sites)
}

/// Every such function in every `.rs` file under `dir`, in file order; files are shown relative to `shown_from`.
///
/// # Errors
/// A folder or a file cannot be read, a file is not under `shown_from`, or as `text_failures_in_source`.
pub fn text_failures_in_dir(dir: &Path, shown_from: &Path) -> Result<Vec<Site>, Failure> {
    let mut files = Vec::new();
    rust_files(dir, &mut files)?;
    files.sort();
    text_failures_in_files(files, shown_from)
}

/// Every such function in every file of every member crate of the workspace at `root` (`member_files`).
///
/// # Errors
/// `root` cannot be resolved, the member files cannot be listed, a file cannot be read, or as `text_failures_in_source`.
pub fn text_failures_in_workspace(root: &Path) -> Result<Vec<Site>, Failure> {
    let whole = fs::canonicalize(root).map_err(|why| Failure::file(root, why))?;
    text_failures_in_files(member_files(&whole)?, &whole)
}
