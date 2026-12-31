//! Ban 17, no wrapper (docs/ban.md): no type that wraps a single value to rename it, in any crate. The check parses each
//! source file with syn and names `file:line` for every struct whose only field is one value (a tuple struct with one field,
//! a named struct with one field) and every enum with exactly one variant that holds one value, outside tests. It reads
//! syntax, never text: no pattern match, no regular expression.
//!
//! Ban 19, no stored list and no finder in the atoms: the src of each atom crate holds no `const` or `static` of an array or
//! slice type and no call of a method named `find`, `position`, `rposition` or `find_map`. It reads each file's tokens, so a
//! macro's body is held as its items are. The `coded!` tables are read from the source by `coded` and `table`, so a test of
//! every refusal needs no list an atom stores.
//!
//! A refusal's code is given once (crates/base/src/lib.rs): `codes_in_source` and `codes_in_workspace` read every `coded!`
//! table of every file, so a test can refuse a number that names two refusals.

use std::fmt;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use proc_macro2::{Delimiter, Group, TokenStream, TokenTree};
use serde::Deserialize;
use syn::visit::{self, Visit};
use support::failure::Failure;
use syn::{Attribute, Fields, ItemEnum, ItemFn, ItemImpl, ItemMod, ItemStruct, ItemType, Meta};

pub mod dropped;
pub mod loose;

/// The shape of a wrapper.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Shape {
    /// A tuple struct with one field.
    TupleStruct,
    /// A named struct with one field.
    NamedStruct,
    /// An enum with exactly one variant, and that variant holds one value.
    EnumOneVariant,
    /// A type alias, `type Name = Target;` (ban 18): a second name of a type, in test code too. An associated type of a
    /// trait or an impl is no alias: the trait names it.
    Alias,
    /// A `const` or `static` of an array or slice type (ban 19): a stored list, in a macro's body too. An array of `()`
    /// holds no value and is no list.
    StoredList,
    /// A call of a method named `find`, `position`, `rposition` or `find_map` (ban 19): a finder.
    Finder,
    /// A trait object, heap box, reference count or leak in an atom crate's code (the property "Zero-cost abstractions",
    /// docs/design/rust-properties.md).
    Indirection,
    /// A line number after the file name of the founder's rulings, in any file of the workspace's code or docs (the rulings'
    /// own rule: cite by topic, with `#` and the topic's name).
    LineCite,
    /// A socket `accept` call outside the one listen owner (`crates/serve/src/listen.rs`, the host's gate and the order door
    /// through it): the one place a program of the engine takes a connection.
    Accept,
    /// A tokio runtime made outside its one owner (`crates/serve/src/runtime.rs`), test code aside: a builder, `Runtime::new` or
    /// `#[tokio::main]`. The owner alone ends a runtime without waiting for its workers.
    RuntimeMade,
    /// A function or method whose failure is a text, `Result<_, String>` (ban 20), in test code and in a macro's body too: no type
    /// says what failed.
    TextFailure,
    /// An `if let Ok(..)` with no `else` or a `while let Ok(..)` (ban 21), in test code and in a macro's body too: the failure is
    /// dropped unseen.
    DroppedFailure,
    /// A derive that names `Copy`, in test code and in a macro's body too: a value is lent or moved, never copied unseen.
    CopyDerive,
}

impl Shape {
    fn text(self) -> &'static str {
        match self {
            Self::TupleStruct => "tuple struct with one field",
            Self::NamedStruct => "named struct with one field",
            Self::EnumOneVariant => "enum with one variant holding one value",
            Self::Alias => "type alias",
            Self::StoredList => "const or static of an array or slice",
            Self::Finder => "call of a finder method",
            Self::Indirection => "trait object, heap box, reference count or leak",
            Self::LineCite => "line cite of the founder's rulings, which a removal shifts",
            Self::Accept => "accept of a connection outside the one listen owner",
            Self::RuntimeMade => "tokio runtime made outside its one owner",
            Self::TextFailure => "function that returns Result<_, String>",
            Self::DroppedFailure => "failure dropped by",
            Self::CopyDerive => "derive that names Copy",
        }
    }
}

/// `at` and `step` more, in `file`: a count of lines, bytes or open comments that does not fit its type is a failure.
fn after(file: &str, at: usize, step: usize) -> Result<usize, Failure> {
    at.checked_add(step).ok_or_else(|| Failure::overflow("a count of lines or bytes").within(&(file, at, step)))
}

/// The atom crates ban 19 holds: their `src`, not their tests.
pub const ATOMS: [&str; 6] = ["base", "record", "trigger", "node", "transaction", "action"];

/// The method names that are a finder (ban 19).
const FINDERS: [&str; 4] = ["find", "position", "rposition", "find_map"];

/// Every stored list and finder of one source text (ban 19), read from its tokens, so a macro's body is read as its items
/// are: `file` is the name shown.
///
/// # Errors
/// The source does not read as tokens.
pub fn lists_in_source(file: &str, source: &str) -> Result<Vec<Site>, Failure> {
    let stream: TokenStream = source.parse().map_err(|why| Failure::missing("tokens of this source", &why).within(file))?;
    let mut sites = Vec::new();
    lists_in_stream(file, stream, &mut sites);
    Ok(sites)
}

fn lists_in_stream(file: &str, stream: TokenStream, sites: &mut Vec<Site>) {
    let trees: Vec<TokenTree> = stream.into_iter().collect();
    let mut rest = trees.as_slice();
    let mut after_quote = false;
    while let [head, tail @ ..] = rest {
        if let TokenTree::Group(group) = head {
            lists_in_stream(file, group.stream(), sites);
        }
        if !after_quote && let Some(site) = stored_list(file, rest) {
            sites.push(site);
        }
        if let Some(site) = finder(file, rest) {
            sites.push(site);
        }
        after_quote = matches!(head, TokenTree::Punct(quote) if quote.as_char() == '\'');
        rest = tail;
    }
}

/// The `const` or `static` item at the head of `at` when its type is an array or a slice, behind a reference or not.
fn stored_list(file: &str, at: &[TokenTree]) -> Option<Site> {
    let [TokenTree::Ident(keyword), tail @ ..] = at else {
        return None;
    };
    if keyword != "const" && keyword != "static" {
        return None;
    }
    let tail = match tail {
        [TokenTree::Ident(word), more @ ..] if word == "mut" => more,
        unchanged => unchanged,
    };
    let tail = match tail {
        [TokenTree::Punct(dollar), more @ ..] if dollar.as_char() == '$' => more,
        unchanged => unchanged,
    };
    let [TokenTree::Ident(name), TokenTree::Punct(colon), typed @ ..] = tail else {
        return None;
    };
    if colon.as_char() != ':' {
        return None;
    }
    let typed = match typed {
        [TokenTree::Punct(amp), TokenTree::Punct(quote), TokenTree::Ident(_lifetime), more @ ..] if amp.as_char() == '&' && quote.as_char() == '\'' => more,
        [TokenTree::Punct(amp), more @ ..] if amp.as_char() == '&' => more,
        unchanged => unchanged,
    };
    let [TokenTree::Group(list), ..] = typed else {
        return None;
    };
    if list.delimiter() != Delimiter::Bracket || of_units(list) {
        return None;
    }
    Some(Site { file: file.to_string(), line: name.span().start().line, name: name.to_string(), shape: Shape::StoredList })
}

/// Whether an array type is of `()`: `[(); N]`.
fn of_units(list: &Group) -> bool {
    let inner: Vec<TokenTree> = list.stream().into_iter().collect();
    matches!(inner.as_slice(), [TokenTree::Group(unit), TokenTree::Punct(semi), ..] if unit.delimiter() == Delimiter::Parenthesis && unit.stream().is_empty() && semi.as_char() == ';')
}

/// The method call at the head of `at` when its name is a finder: `.find(`.
fn finder(file: &str, at: &[TokenTree]) -> Option<Site> {
    let [TokenTree::Punct(dot), TokenTree::Ident(name), TokenTree::Group(arguments), ..] = at else {
        return None;
    };
    if dot.as_char() != '.' || arguments.delimiter() != Delimiter::Parenthesis || !FINDERS.iter().any(|finder| name == finder) {
        return None;
    }
    Some(Site { file: file.to_string(), line: name.span().start().line, name: name.to_string(), shape: Shape::Finder })
}

/// Every stored list and finder in every `.rs` file under `dir`, in file order; files are shown relative to `shown_from`.
///
/// # Errors
/// A folder or a file cannot be read, a file is not under `shown_from`, or a source does not read as tokens.
pub fn lists_in_dir(dir: &Path, shown_from: &Path) -> Result<Vec<Site>, Failure> {
    let mut files = Vec::new();
    rust_files(dir, &mut files)?;
    files.sort();
    let mut sites = Vec::new();
    for path in files {
        let source = fs::read_to_string(&path).map_err(|why| Failure::file(&path, why))?;
        let shown = path
            .strip_prefix(shown_from)
            .map_err(|_not_under| Failure::outside(&path, shown_from))?;
        sites.extend(lists_in_source(&shown.display().to_string(), &source)?);
    }
    Ok(sites)
}

/// Every stored list and finder in the src of the atom crates (`ATOMS`) of the workspace at `root`.
///
/// # Errors
/// As `lists_in_dir`.
pub fn lists_in_atoms(root: &Path) -> Result<Vec<Site>, Failure> {
    let mut sites = Vec::new();
    for atom in ATOMS {
        sites.extend(lists_in_dir(&root.join("crates").join(atom).join("src"), root)?);
    }
    Ok(sites)
}

/// The engine crates whose src ban 19 also scans, beside the atom crates (founder, 2026-11-23: "yes." to extending ban 19
/// from the atom crates to every engine crate's source). A crate this checkout does not hold yet (a lane's) is skipped.
pub const ENGINE_CRATES: [&str; 9] = ["engine", "unit", "store", "operators", "seal", "sealer", "contract", "front", "portal"];

/// Every stored list and finder in the src of every engine crate (`ENGINE_CRATES`) that stands in the workspace at `root`.
///
/// # Errors
/// As `lists_in_dir`.
pub fn lists_in_engine(root: &Path) -> Result<Vec<Site>, Failure> {
    let mut sites = Vec::new();
    for krate in ENGINE_CRATES {
        let dir = root.join("crates").join(krate).join("src");
        if dir.is_dir() {
            sites.extend(lists_in_dir(&dir, root)?);
        }
    }
    Ok(sites)
}

/// The text that is a runtime indirection (the property "Zero-cost abstractions"): a trait object, a heap box, a reference
/// count, a leak. Each is searched as plain text in code, never in a comment.
pub const INDIRECTIONS: [&str; 9] = ["dyn ", "Box<", "Box::", "Arc<", "Arc::", "Rc<", "Rc::", ".leak(", "Box::leak"];

/// `source` with every comment (line, doc and block, nested blocks too) removed and every newline kept, so a line number
/// still names the line of the source. A comment mark inside a string or a character literal opens no comment. Each open block
/// comment is held on a stack, so no count of them is kept.
fn without_comments(source: &str) -> String {
    let mut out = String::with_capacity(source.len());
    let mut chars = source.chars().peekable();
    let mut in_string = false;
    let mut in_line = false;
    let mut open: Vec<char> = Vec::new();
    while let Some(c) = chars.next() {
        if in_line {
            if c == '\n' {
                in_line = false;
                out.push(c);
            }
        } else if !open.is_empty() {
            if c == '*' && chars.next_if_eq(&'/').is_some() {
                let _closed = open.pop();
            } else if c == '/' && chars.next_if_eq(&'*').is_some() {
                open.push(c);
            } else if c == '\n' {
                out.push(c);
            }
        } else if in_string {
            out.push(c);
            if c == '\\' {
                if let Some(escaped) = chars.next() {
                    out.push(escaped);
                }
            } else if c == '"' {
                in_string = false;
            }
        } else if c == '"' {
            in_string = true;
            out.push(c);
        } else if c == '\'' {
            out.push(c);
            if chars.peek() == Some(&'"') || chars.peek() == Some(&'\\') {
                if let Some(next) = chars.next() {
                    out.push(next);
                }
                if let Some(next) = chars.next() {
                    out.push(next);
                }
            }
        } else if c == '/' && chars.next_if_eq(&'/').is_some() {
            in_line = true;
        } else if c == '/' && chars.next_if_eq(&'*').is_some() {
            open.push(c);
        } else {
            out.push(c);
        }
    }
    out
}

/// Every indirection (`INDIRECTIONS`) in the code of one source text, outside comments: the first one of each line, by plain
/// text search. `file` is the name shown.
#[must_use]
pub fn indirections_in_source(file: &str, source: &str) -> Vec<Site> {
    let code = without_comments(source);
    let mut sites = Vec::new();
    for (number, line) in (1..).zip(code.lines()) {
        if let Some(found) = INDIRECTIONS.iter().find(|text| line.contains(**text)) {
            sites.push(Site { file: file.to_string(), line: number, name: found.trim().to_string(), shape: Shape::Indirection });
        }
    }
    sites
}

/// Every indirection in every `.rs` file under `dir`, in file order; files are shown relative to `shown_from`.
///
/// # Errors
/// A folder or a file cannot be read, or a file is not under `shown_from`.
pub fn indirections_in_dir(dir: &Path, shown_from: &Path) -> Result<Vec<Site>, Failure> {
    let mut files = Vec::new();
    rust_files(dir, &mut files)?;
    files.sort();
    let mut sites = Vec::new();
    for path in files {
        let source = fs::read_to_string(&path).map_err(|why| Failure::file(&path, why))?;
        let shown = path
            .strip_prefix(shown_from)
            .map_err(|_not_under| Failure::outside(&path, shown_from))?;
        sites.extend(indirections_in_source(&shown.display().to_string(), &source));
    }
    Ok(sites)
}

/// Every indirection in the src of the atom crates (`ATOMS`) of the workspace at `root`.
///
/// # Errors
/// As `indirections_in_dir`.
pub fn indirections_in_atoms(root: &Path) -> Result<Vec<Site>, Failure> {
    let mut sites = Vec::new();
    for atom in ATOMS {
        sites.extend(indirections_in_dir(&root.join("crates").join(atom).join("src"), root)?);
    }
    Ok(sites)
}

/// A Box the compiler requires, with why it stays and is not counted as a runtime cost: a recursive type has no size without
/// the indirection, or clippy's `large_enum_variant` requires it because the enum's other variant is empty. Founder,
/// 2026-11-23: "yes. as long as it's the correct production grade design", to the question that the seven Boxes stay as the
/// compiler-required indirection, each site naming its reason, none removed.
pub const REQUIRED_BOXES: [(&str, usize, &str); 7] = [
    ("crates/engine/src/kind_rules/carried.rs", 120, "Source::Moved holds Declaring; clippy's large_enum_variant requires the Box because the other variant, Declared, is empty"),
    ("crates/engine/src/kind_rules/carried.rs", 132, "the one constructor of Source::Moved's required Box"),
    ("crates/engine/src/kind_rules/carried.rs", 179, "Carries::Version holds Carried; clippy's large_enum_variant requires the Box because the other variant, Nothing, is empty"),
    ("crates/engine/src/kind_rules/carried.rs", 270, "the one constructor of Source::Moved's required Box"),
    ("crates/engine/src/kind_rules/carried.rs", 421, "the one constructor of Carries::Version's required Box"),
    ("crates/operators/src/rule/operand.rs", 63, "Operand::Check holds Rule recursively; a recursive type has no size without the Box"),
    ("crates/operators/src/rule/operand.rs", 115, "the one constructor of Operand::Check's required Box"),
];

/// `sites` without the Boxes the compiler requires (`REQUIRED_BOXES`), each left in the source with its reason.
#[must_use]
pub fn without_required_boxes(sites: Vec<Site>) -> Vec<Site> {
    sites.into_iter().filter(|site| !REQUIRED_BOXES.iter().any(|(file, line, _reason)| site.file.as_str() == *file && site.line == *line)).collect()
}

/// One wrapper found: where it stands and what it is.
#[derive(Clone, PartialEq, Eq)]
pub struct Site {
    /// The file, as shown (relative to the root given to the scan).
    pub file: String,
    /// The line of the type's name.
    pub line: usize,
    /// The type's name; for an enum, the enum and its variant.
    pub name: String,
    /// What shape of wrapper it is.
    pub shape: Shape,
}

impl fmt::Display for Site {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(out, "{}:{}: {} {}", self.file, self.line, self.shape.clone().text(), self.name)
    }
}

/// The site as `Display` writes it, `file:line` first, so a failure that names many sites reads one a line.
impl fmt::Debug for Site {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Display::fmt(self, out)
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

struct Finder<'a> {
    file: &'a str,
    sites: Vec<Site>,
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

    fn visit_item_impl(&mut self, node: &'ast ItemImpl) {
        if !is_test(&node.attrs) {
            visit::visit_item_impl(self, node);
        }
    }

    fn visit_item_struct(&mut self, node: &'ast ItemStruct) {
        if is_test(&node.attrs) {
            return;
        }
        if node.fields.len() == 1 {
            let shape = if let Fields::Unnamed(_) = &node.fields { Shape::TupleStruct } else { Shape::NamedStruct };
            self.sites.push(Site {
                file: self.file.to_string(),
                line: node.ident.span().start().line,
                name: node.ident.to_string(),
                shape,
            });
        }
        visit::visit_item_struct(self, node);
    }

    fn visit_item_enum(&mut self, node: &'ast ItemEnum) {
        if is_test(&node.attrs) {
            return;
        }
        let mut variants = node.variants.iter();
        if let (Some(only), None) = (variants.next(), variants.next())
            && only.fields.len() == 1
        {
            self.sites.push(Site {
                file: self.file.to_string(),
                line: node.ident.span().start().line,
                name: format!("{}::{}", node.ident, only.ident),
                shape: Shape::EnumOneVariant,
            });
        }
        visit::visit_item_enum(self, node);
    }
}

/// Every type alias of a source text (ban 18), test code included: syn's free `type` item. A trait's or an impl's
/// associated type is another item (`TraitItemType`, `ImplItemType`) and is not visited.
struct Aliases<'a> {
    file: &'a str,
    sites: Vec<Site>,
}

impl<'ast> Visit<'ast> for Aliases<'_> {
    fn visit_item_type(&mut self, node: &'ast ItemType) {
        self.sites.push(Site { file: self.file.to_string(), line: node.ident.span().start().line, name: node.ident.to_string(), shape: Shape::Alias });
        visit::visit_item_type(self, node);
    }
}

/// Every type alias in one source text; `file` is the name shown for it.
///
/// # Errors
/// The source does not parse.
pub fn aliases_in_source(file: &str, source: &str) -> Result<Vec<Site>, Failure> {
    let parsed = syn::parse_file(source).map_err(|why| Failure::unparsed(Path::new(file), why))?;
    let mut finder = Aliases { file, sites: Vec::new() };
    finder.visit_file(&parsed);
    Ok(finder.sites)
}

/// Every type alias in every `.rs` file under `dir`, in file order, but under the directories `skipped`; files are shown
/// relative to `shown_from`.
///
/// # Errors
/// A folder or a file cannot be read, a file is not under `shown_from`, or a source does not parse.
pub fn aliases_in_dir(dir: &Path, shown_from: &Path, skipped: &[PathBuf]) -> Result<Vec<Site>, Failure> {
    let mut files = Vec::new();
    rust_files(dir, &mut files)?;
    files.sort();
    let mut sites = Vec::new();
    for path in files {
        if skipped.iter().any(|skip| path.starts_with(skip)) {
            continue;
        }
        let source = fs::read_to_string(&path).map_err(|why| Failure::file(&path, why))?;
        let shown = path
            .strip_prefix(shown_from)
            .map_err(|_not_under| Failure::outside(&path, shown_from))?;
        sites.extend(aliases_in_source(&shown.display().to_string(), &source)?);
    }
    Ok(sites)
}

/// Every type alias in the workspace at `root`: every `.rs` file under `crates/` and `tests/`, sources and tests alike, but the
/// planted fixtures of this check (`tests/ban/fixtures`) and build output (`target`).
///
/// # Errors
/// As `aliases_in_dir`.
pub fn aliases_in_workspace(root: &Path) -> Result<Vec<Site>, Failure> {
    let skipped = vec![root.join("tests").join("ban").join("fixtures"), root.join("crates").join("target"), root.join("tests").join("target")];
    let mut sites = aliases_in_dir(&root.join("crates"), root, &skipped)?;
    sites.extend(aliases_in_dir(&root.join("tests"), root, &skipped)?);
    Ok(sites)
}

/// One refusal a `coded!` table names, as its source writes it: the table's enum, the variant and its code.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Code {
    /// The enum the table codes.
    pub table: String,
    /// The variant.
    pub variant: String,
    /// The code, `JG` and its digits.
    pub code: String,
}

macro_rules! text_by_name {
    ($($name:ident = $text:literal,)+) => {
        /// The text of the code `name` of `base::Code`, read from the enum's own table.
        fn code_text(name: &str) -> Result<String, Failure> {
            match name {
                $(held if held == stringify!($name) => Ok(String::from($text)),)+
                unknown => Err(Failure::missing("code of this name in base::Code", unknown)),
            }
        }
    };
}
base::every_code!(text_by_name);

/// Every refusal of its own that holds no data in the `coded!` table of the enum `table` in the source file `file`: the
/// variants after `passes [..]` and `carries [..]`, each with its code, in the table's order. The table is read with syn from
/// the source, so no atom holds a list of its refusals (ban 19). A file with no such table is a failure.
///
/// # Errors
/// The file cannot be read or does not parse, holds no `coded!` table of this enum, or the table's entries do not read.
pub fn coded(file: &Path, table: &str) -> Result<Vec<Code>, Failure> {
    let source = fs::read_to_string(file).map_err(|why| Failure::file(file, why))?;
    let parsed = syn::parse_file(&source).map_err(|why| Failure::unparsed(file, why))?;
    let mut tables = Tables { tables: Vec::new() };
    tables.visit_file(&parsed);
    for tokens in tables.tables {
        let trees: Vec<TokenTree> = tokens.into_iter().collect();
        let [TokenTree::Ident(named), entries @ ..] = trees.as_slice() else {
            return Err(Failure::missing("enum named first in a coded! table", &trees).within(file));
        };
        if named != table {
            continue;
        }
        let mut codes = Vec::new();
        let mut rest = entries;
        while !rest.is_empty() {
            rest = match rest {
                [TokenTree::Ident(word), TokenTree::Group(_listed), tail @ ..] if word == "passes" || word == "carries" => tail,
                [TokenTree::Ident(variant), TokenTree::Punct(equals), TokenTree::Literal(literal), tail @ ..] if equals.as_char() == '=' => {
                    let code = syn::parse2::<syn::LitStr>(TokenStream::from(TokenTree::Literal(literal.clone())))
                        .map_err(|why| Failure::unparsed(file, why).within(&(table, variant)))?;
                    codes.push(Code { table: table.to_string(), variant: variant.to_string(), code: code.value() });
                    match tail {
                        [TokenTree::Punct(comma), after @ ..] if comma.as_char() == ',' => after,
                        _no_comma => tail,
                    }
                }
                [TokenTree::Ident(variant), TokenTree::Punct(equals), TokenTree::Ident(_root), TokenTree::Punct(_), TokenTree::Punct(_), TokenTree::Ident(owner), TokenTree::Punct(_), TokenTree::Punct(_), TokenTree::Ident(named), tail @ ..] if equals.as_char() == '=' && owner == "Code" => {
                    let code = code_text(&named.to_string()).map_err(|why| why.within(table).within(file))?;
                    codes.push(Code { table: table.to_string(), variant: variant.to_string(), code });
                    match tail {
                        [TokenTree::Punct(comma), after @ ..] if comma.as_char() == ',' => after,
                        _no_comma => tail,
                    }
                }
                entry => return Err(Failure::missing("`Variant = \"JG..\"` at the head of a coded! table's entries", entry).within(table).within(file)),
            };
        }
        return Ok(codes);
    }
    Err(Failure::missing("coded! table of this enum", table).within(file))
}

/// The refusals of the `coded!` table of `table` in `file`, each read back through the compiled table: `read` gives the value a
/// code's number names (the table's own `from_number`), and each value must show the code and the variant the source gives it
/// (`code`, its `Debug`). The list a test of every code walks, made from the source, never stored by an atom (ban 19).
///
/// # Errors
/// The source's failure; a code the table reads as no value, or as a value of another code or variant.
pub fn table<R: fmt::Debug>(file: &Path, table: &str, read: impl Fn(&str) -> Result<R, Failure>, code: impl Fn(&R) -> &'static str) -> Result<Vec<R>, Failure> {
    let mut values = Vec::new();
    for entry in coded(file, table)? {
        let value = read(&entry.code).map_err(|why| why.within(&entry))?;
        if code(&value) != entry.code || format!("{value:?}") != entry.variant {
            return Err(Failure::unequal("the refusal read back, with its code", &entry, &(&value, code(&value))));
        }
        values.push(value);
    }
    Ok(values)
}

/// Every code of every `coded!` table in the source file `file`: the codes a table's `carries [..]` names too, in the
/// order each table writes them. The tables are read with syn, as `coded` reads one. A `coded!` macro whose path is not
/// `base::coded` or `crate::coded` is no table (`tests/support`'s own `coded!` maps enum types and codes none).
///
/// # Errors
/// The source does not parse, or a table's entries do not read.
pub fn codes_in_source(file: &str, source: &str) -> Result<Vec<Code>, Failure> {
    let parsed = syn::parse_file(source).map_err(|why| Failure::unparsed(Path::new(file), why))?;
    let mut reader = Codes { file, read: Vec::new(), failure: None };
    reader.visit_file(&parsed);
    match reader.failure {
        Some(failure) => Err(failure),
        None => Ok(reader.read),
    }
}

/// What `cargo metadata --no-deps` says of the workspace: its members' ids and the packages.
#[derive(Debug, Deserialize)]
struct Metadata {
    workspace_members: Vec<String>,
    packages: Vec<Package>,
}

/// One package and the targets Cargo builds of it.
#[derive(Debug, Deserialize)]
struct Package {
    id: String,
    targets: Vec<Target>,
}

/// One target: its name and its root source file.
#[derive(Debug, Deserialize)]
struct Target {
    name: String,
    src_path: PathBuf,
}

/// The workspace at `root` as `cargo metadata` gives it, offline.
fn metadata(root: &Path) -> Result<Metadata, Failure> {
    let output = Command::new("cargo")
        .args(["metadata", "--format-version", "1", "--offline", "--no-deps"])
        .current_dir(root)
        .output()
        .map_err(|why| Failure::file(Path::new("cargo"), why).within(root))?;
    if !output.status.success() {
        let said = String::from_utf8_lossy(&output.stderr);
        return Err(Failure::unequal("how cargo metadata ended", "success", &(output.status, said)).within(root));
    }
    serde_json::from_slice(&output.stdout).map_err(|why| Failure::from(why).within("the typed shape of cargo metadata").within(root))
}

/// Every `.rs` file under the directory of each target's root source file, for each member crate `cargo metadata` names of the
/// workspace at `root`, each once and in order. A program or a fixture a member only holds as data is no target.
fn member_files(root: &Path) -> Result<Vec<PathBuf>, Failure> {
    let workspace = metadata(root)?;
    let mut files = Vec::new();
    for member in &workspace.workspace_members {
        let mut packages = workspace.packages.iter().filter(|package| package.id == *member);
        let package = packages.next().ok_or_else(|| Failure::missing("package of this member in cargo metadata", member).within(root))?;
        for target in &package.targets {
            let dir = target
                .src_path
                .parent()
                .ok_or_else(|| Failure::missing("directory of a target's root source file", &(&target.name, &target.src_path)).within(member))?;
            rust_files(dir, &mut files)?;
        }
    }
    // Targets of one crate share directories (`src`, `tests`): each file is read once.
    files.sort();
    files.dedup();
    Ok(files)
}

/// Every code of every `coded!` table in the workspace at `root`: every file of `member_files`, so the codes of a program or a
/// fixture are not counted. A code given twice names two refusals with one stored number.
///
/// # Errors
/// The member files cannot be listed, a file cannot be read, or as `codes_in_source`.
pub fn codes_in_workspace(root: &Path) -> Result<Vec<Code>, Failure> {
    let mut codes = Vec::new();
    for path in member_files(root)? {
        let source = fs::read_to_string(&path).map_err(|why| Failure::file(&path, why))?;
        codes.extend(codes_in_source(&path.display().to_string(), &source)?);
    }
    Ok(codes)
}

struct Codes<'a> {
    file: &'a str,
    read: Vec<Code>,
    failure: Option<Failure>,
}

impl<'ast> Visit<'ast> for Codes<'_> {
    fn visit_macro(&mut self, node: &'ast syn::Macro) {
        let segments = &node.path.segments;
        let is_table = segments.len() == 2
            && (segments[0].ident == "base" || segments[0].ident == "crate")
            && segments[1].ident == "coded";
        if is_table && self.failure.is_none() {
            match codes_of_tokens(node.tokens.clone()) {
                Ok(mut found) => self.read.append(&mut found),
                Err(why) => self.failure = Some(why.within(self.file)),
            }
        }
        visit::visit_macro(self, node);
    }
}

fn codes_of_tokens(tokens: TokenStream) -> Result<Vec<Code>, Failure> {
    let trees: Vec<TokenTree> = tokens.into_iter().collect();
    let [TokenTree::Ident(table), entries @ ..] = trees.as_slice() else {
        return Err(Failure::missing("enum named first in a coded! table", &trees));
    };
    codes_of_entries(table, entries)
}

fn codes_of_entries(table: &proc_macro2::Ident, entries: &[TokenTree]) -> Result<Vec<Code>, Failure> {
    let mut codes = Vec::new();
    let mut rest = entries;
    while !rest.is_empty() {
        rest = match rest {
            [TokenTree::Ident(word), TokenTree::Group(_listed), tail @ ..] if word == "passes" => tail,
            [TokenTree::Ident(word), TokenTree::Group(listed), tail @ ..] if word == "carries" => {
                let inside: Vec<TokenTree> = listed.stream().into_iter().collect();
                codes.extend(codes_of_entries(table, &inside)?);
                tail
            }
            [TokenTree::Ident(variant), TokenTree::Punct(equals), TokenTree::Literal(literal), tail @ ..] if equals.as_char() == '=' => {
                let code = syn::parse2::<syn::LitStr>(TokenStream::from(TokenTree::Literal(literal.clone())))
                    .map_err(|why| Failure::missing("text of the variant's code", &why).within(&(table, variant)))?;
                codes.push(Code { table: table.to_string(), variant: variant.to_string(), code: code.value() });
                match tail {
                    [TokenTree::Punct(comma), after @ ..] if comma.as_char() == ',' => after,
                    _no_comma => tail,
                }
            }
            [TokenTree::Ident(variant), TokenTree::Punct(equals), TokenTree::Ident(_root), TokenTree::Punct(_), TokenTree::Punct(_), TokenTree::Ident(owner), TokenTree::Punct(_), TokenTree::Punct(_), TokenTree::Ident(named), tail @ ..] if equals.as_char() == '=' && owner == "Code" => {
                let code = code_text(&named.to_string()).map_err(|why| why.within(table))?;
                codes.push(Code { table: table.to_string(), variant: variant.to_string(), code });
                match tail {
                    [TokenTree::Punct(comma), after @ ..] if comma.as_char() == ',' => after,
                    _no_comma => tail,
                }
            }
            entry => return Err(Failure::missing("`Variant = \"JG..\"` at the head of a coded! table's entries", entry).within(table)),
        };
    }
    Ok(codes)
}

/// The token streams of every `coded!` call of a source file.
struct Tables {
    tables: Vec<TokenStream>,
}

impl<'ast> Visit<'ast> for Tables {
    fn visit_macro(&mut self, node: &'ast syn::Macro) {
        if node.path.segments.last().is_some_and(|last| last.ident == "coded") {
            self.tables.push(node.tokens.clone());
        }
        visit::visit_macro(self, node);
    }
}

/// Every wrapper in one source text; `file` is the name shown for it.
///
/// # Errors
/// The source does not parse.
pub fn sites_in_source(file: &str, source: &str) -> Result<Vec<Site>, Failure> {
    let parsed = syn::parse_file(source).map_err(|why| Failure::unparsed(Path::new(file), why))?;
    let mut finder = Finder { file, sites: Vec::new() };
    finder.visit_file(&parsed);
    Ok(finder.sites)
}

fn rust_files(dir: &Path, found: &mut Vec<PathBuf>) -> Result<(), Failure> {
    let entries = fs::read_dir(dir).map_err(|why| Failure::file(dir, why))?;
    for entry in entries {
        let path = entry.map_err(|why| Failure::file(dir, why))?.path();
        if path.is_dir() {
            rust_files(&path, found)?;
        } else if path.extension().is_some_and(|ext| ext == "rs") {
            found.push(path);
        }
    }
    Ok(())
}

/// Every wrapper in every `.rs` file under `dir`, in file order; files are shown relative to `shown_from`.
///
/// # Errors
/// A folder or a file cannot be read, a file is not under `shown_from`, or a source does not parse.
pub fn sites_in_dir(dir: &Path, shown_from: &Path) -> Result<Vec<Site>, Failure> {
    let mut files = Vec::new();
    rust_files(dir, &mut files)?;
    files.sort();
    let mut sites = Vec::new();
    for path in files {
        let source = fs::read_to_string(&path).map_err(|why| Failure::file(&path, why))?;
        let shown = path
            .strip_prefix(shown_from)
            .map_err(|_not_under| Failure::outside(&path, shown_from))?;
        sites.extend(sites_in_source(&shown.display().to_string(), &source)?);
    }
    Ok(sites)
}

/// Every wrapper in `crates/*/src` of the workspace at `root`.
///
/// # Errors
/// The folder `crates` cannot be read, or as `sites_in_dir`.
pub fn sites_in_workspace(root: &Path) -> Result<Vec<Site>, Failure> {
    let crates = root.join("crates");
    let entries = fs::read_dir(&crates).map_err(|why| Failure::file(&crates, why))?;
    let mut sources = Vec::new();
    for entry in entries {
        let path = entry.map_err(|why| Failure::file(&crates, why))?.path();
        let src = path.join("src");
        if src.is_dir() {
            sources.push(src);
        }
    }
    sources.sort();
    let mut sites = Vec::new();
    for src in sources {
        sites.extend(sites_in_dir(&src, root)?);
    }
    Ok(sites)
}

/// Every socket `accept` in the `.rs` files under `dir` but `allowed`, in file order; files are shown relative to `shown_from`.
/// A line that is a comment names no call.
///
/// # Errors
/// A folder or a file cannot be read, or a file is not under `shown_from`.
pub fn accepts_in_dir(dir: &Path, shown_from: &Path, allowed: &Path) -> Result<Vec<Site>, Failure> {
    let mut files = Vec::new();
    rust_files(dir, &mut files)?;
    files.sort();
    let mut sites = Vec::new();
    for path in files {
        if path == allowed {
            continue;
        }
        let source = fs::read_to_string(&path).map_err(|why| Failure::file(&path, why))?;
        let shown = path
            .strip_prefix(shown_from)
            .map_err(|_not_under| Failure::outside(&path, shown_from))?;
        let shown = shown.display().to_string();
        for (at, line) in source.lines().enumerate() {
            if line.contains(".accept(") && !line.trim_start().starts_with("//") {
                sites.push(Site { file: shown.clone(), line: after(&shown, at, 1)?, name: String::from(".accept"), shape: Shape::Accept });
            }
        }
    }
    Ok(sites)
}

/// Every socket `accept` in `crates/*/src` of the workspace at `root` but the one listen owner, `crates/serve/src/listen.rs`.
///
/// # Errors
/// The folder `crates` cannot be read, or as `accepts_in_dir`.
pub fn accepts_in_workspace(root: &Path) -> Result<Vec<Site>, Failure> {
    let crates = root.join("crates");
    let entries = fs::read_dir(&crates).map_err(|why| Failure::file(&crates, why))?;
    let allowed = root.join("crates").join("serve").join("src").join("listen.rs");
    let mut sources = Vec::new();
    for entry in entries {
        let path = entry.map_err(|why| Failure::file(&crates, why))?.path();
        let src = path.join("src");
        if src.is_dir() {
            sources.push(src);
        }
    }
    sources.sort();
    let mut sites = Vec::new();
    for src in sources {
        sites.extend(accepts_in_dir(&src, root, &allowed)?);
    }
    Ok(sites)
}

/// The making of a tokio runtime that `path` names, as its last two names write it, with its line: a builder of either flavour,
/// `Runtime::new` or `tokio::main`.
fn runtime_made(path: &syn::Path) -> Option<(String, usize)> {
    let last = path.segments.last()?;
    let name = match path.segments.iter().rev().nth(1) {
        Some(owner) => format!("{}::{}", owner.ident, last.ident),
        None => last.ident.to_string(),
    };
    let built = last.ident == "new_multi_thread" || last.ident == "new_current_thread";
    (built || name == "Runtime::new" || name == "tokio::main").then_some((name, last.ident.span().start().line))
}

struct Runtimes<'a> {
    file: &'a str,
    sites: Vec<Site>,
}

impl<'ast> Visit<'ast> for Runtimes<'_> {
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

    fn visit_item_impl(&mut self, node: &'ast ItemImpl) {
        if !is_test(&node.attrs) {
            visit::visit_item_impl(self, node);
        }
    }

    fn visit_path(&mut self, node: &'ast syn::Path) {
        if let Some((name, line)) = runtime_made(node) {
            self.sites.push(Site { file: self.file.to_string(), line, name, shape: Shape::RuntimeMade });
        }
        visit::visit_path(self, node);
    }
}

/// Every tokio runtime made in the `.rs` files under `dir` but `allowed`, test code aside, in file order; files are shown relative to
/// `shown_from`.
///
/// # Errors
/// A folder or a file cannot be read, a file is not under `shown_from`, or a source does not parse.
pub fn runtimes_in_dir(dir: &Path, shown_from: &Path, allowed: &Path) -> Result<Vec<Site>, Failure> {
    let mut files = Vec::new();
    rust_files(dir, &mut files)?;
    files.sort();
    let mut sites = Vec::new();
    for path in files {
        if path == allowed {
            continue;
        }
        let source = fs::read_to_string(&path).map_err(|why| Failure::file(&path, why))?;
        let shown = path
            .strip_prefix(shown_from)
            .map_err(|_not_under| Failure::outside(&path, shown_from))?;
        let shown = shown.display().to_string();
        let parsed = syn::parse_file(&source).map_err(|why| Failure::unparsed(&path, why))?;
        let mut runtimes = Runtimes { file: &shown, sites: Vec::new() };
        runtimes.visit_file(&parsed);
        sites.extend(runtimes.sites);
    }
    Ok(sites)
}

/// Every tokio runtime made in `crates/*/src` of the workspace at `root` but in its one owner, `crates/serve/src/runtime.rs`.
///
/// # Errors
/// The folder `crates` cannot be read, or as `runtimes_in_dir`.
pub fn runtimes_in_workspace(root: &Path) -> Result<Vec<Site>, Failure> {
    let crates = root.join("crates");
    let entries = fs::read_dir(&crates).map_err(|why| Failure::file(&crates, why))?;
    let allowed = root.join("crates").join("serve").join("src").join("runtime.rs");
    let mut sources = Vec::new();
    for entry in entries {
        let path = entry.map_err(|why| Failure::file(&crates, why))?.path();
        let src = path.join("src");
        if src.is_dir() {
            sources.push(src);
        }
    }
    sources.sort();
    let mut sites = Vec::new();
    for src in sources {
        sites.extend(runtimes_in_dir(&src, root, &allowed)?);
    }
    Ok(sites)
}

/// Every derive of one source text that names `Copy`, by that name or by its path, at the line the derive opens on; a derive written
/// over many lines is read whole. `file` is the name shown.
///
/// # Errors
/// `Failure` when a count of lines does not fit its type.
pub fn copies_in_source(file: &str, source: &str) -> Result<Vec<Site>, Failure> {
    let mut sites = Vec::new();
    let mut line = 1_usize;
    for (place, part) in source.split("derive(").enumerate() {
        let listed = match part.split_once(')') {
            Some((listed, _rest)) => listed,
            None => part,
        };
        if place > 0 && listed.split(',').map(str::trim).any(|name| name == "Copy" || name.ends_with("::Copy")) {
            sites.push(Site { file: file.to_string(), line, name: String::from("Copy"), shape: Shape::CopyDerive });
        }
        line = after(file, line, part.matches('\n').count())?;
    }
    Ok(sites)
}

/// Every derive that names `Copy` in every file under `crates`, `tests` and `tools` of the workspace at `root`, in file order.
///
/// # Errors
/// `Failure` when a directory or a file cannot be read, or as `copies_in_source`.
pub fn copies_in_workspace(root: &Path) -> Result<Vec<Site>, Failure> {
    let mut files = Vec::new();
    for dir in ["crates", "tests", "tools"] {
        all_files(&root.join(dir), &[], &mut files)?;
    }
    files.sort();
    let mut sites = Vec::new();
    for path in files {
        let source = fs::read(&path).map_err(|why| Failure::file(&path, why))?;
        let shown = path
            .strip_prefix(root)
            .map_err(|_not_under| Failure::outside(&path, root))?;
        sites.extend(copies_in_source(&shown.display().to_string(), &String::from_utf8_lossy(&source))?);
    }
    Ok(sites)
}

/// The file name of the founder's rulings, as a cite writes it. A cite by topic is this name, `#` and the topic; a cite by
/// line is this name, `:` and a digit, which is what the check refuses.
const RULINGS_FILE: &str = "founder-rulings.md";

/// The bytes of one line that stand inside straight double quotes: a recorded quote, never a citation. A backslash before
/// a quote keeps it inside the quote it already stands in (his words may carry a quote of their own, 2026-11-25).
fn quoted_positions(line: &[u8]) -> Vec<bool> {
    let mut quoted = Vec::with_capacity(line.len());
    let mut inside = false;
    let mut escaped = false;
    for byte in line {
        if escaped {
            escaped = false;
            quoted.push(false);
        } else if *byte == b'\\' {
            escaped = true;
            quoted.push(false);
        } else if *byte == b'"' {
            inside = !inside;
            quoted.push(inside);
        } else {
            quoted.push(inside);
        }
    }
    quoted
}

/// Every cite of the rulings by line number in one source, as bytes (any file, no decoding): the file name, a `:`, then
/// digits and, for a range, a `-` and digits. `file` is the name shown. A `:` followed by anything but a digit is no cite
/// by line.
/// A cite inside straight double quotes is a recorded quote, not a citation, so it passes.
///
/// # Errors
/// The number of a line, or a place in it, is past what its type holds.
pub fn line_cites_in_source(file: &str, source: &[u8]) -> Result<Vec<Site>, Failure> {
    let mut sites = Vec::new();
    let needle = RULINGS_FILE.as_bytes();
    for (index, line) in source.split(|byte| *byte == b'\n').enumerate() {
        let quoted = quoted_positions(line);
        let number = after(file, index, 1)?;
        let mut from = 0usize;
        while let Some(found) = line.get(from..).and_then(|rest| rest.windows(needle.len()).position(|window| window == needle)) {
            let start = after(file, from, found)?;
            let named = after(file, start, needle.len())?;
            from = named;
            if quoted.get(start).is_some_and(|inside| *inside) {
                continue;
            }
            if line.get(named) != Some(&b':') {
                continue;
            }
            let digits_start = after(file, named, 1)?;
            let mut end = digits_start;
            while line.get(end).is_some_and(u8::is_ascii_digit) {
                end = after(file, end, 1)?;
            }
            if end == digits_start {
                continue;
            }
            if line.get(end) == Some(&b'-') {
                let range_start = after(file, end, 1)?;
                let mut range_end = range_start;
                while line.get(range_end).is_some_and(u8::is_ascii_digit) {
                    range_end = after(file, range_end, 1)?;
                }
                if range_end > range_start {
                    end = range_end;
                }
            }
            let text = line.get(start..end).ok_or_else(|| Failure::missing("bytes of a cite in its line", &(start, end)).within(&(file, number)))?;
            let name = String::from_utf8_lossy(text).into_owned();
            sites.push(Site { file: file.to_string(), line: number, name, shape: Shape::LineCite });
        }
    }
    Ok(sites)
}

/// Every file under `dir`, whatever its kind, but not under a directory named `target` nor under one of `skipped`.
fn all_files(dir: &Path, skipped: &[PathBuf], found: &mut Vec<PathBuf>) -> Result<(), Failure> {
    let entries = fs::read_dir(dir).map_err(|why| Failure::file(dir, why))?;
    for entry in entries {
        let path = entry.map_err(|why| Failure::file(dir, why))?.path();
        if skipped.iter().any(|skip| path.starts_with(skip)) {
            continue;
        }
        if path.is_dir() {
            if path.file_name().is_some_and(|name| name == "target") {
                continue;
            }
            all_files(&path, skipped, found)?;
        } else {
            found.push(path);
        }
    }
    Ok(())
}

/// Every cite of the rulings by line number in every file under `dir`, in file order, but under the paths `skipped`; files are
/// shown relative to `shown_from`.
///
/// # Errors
/// A folder or a file cannot be read, a file is not under `shown_from`, or as `line_cites_in_source`.
pub fn line_cites_in_dir(dir: &Path, shown_from: &Path, skipped: &[PathBuf]) -> Result<Vec<Site>, Failure> {
    let mut files = Vec::new();
    all_files(dir, skipped, &mut files)?;
    files.sort();
    let mut sites = Vec::new();
    for path in files {
        let source = fs::read(&path).map_err(|why| Failure::file(&path, why))?;
        let shown = path
            .strip_prefix(shown_from)
            .map_err(|_not_under| Failure::outside(&path, shown_from))?;
        sites.extend(line_cites_in_source(&shown.display().to_string(), &source)?);
    }
    Ok(sites)
}

/// Every cite of the rulings by line number in `crates`, `tests`, `tools`, `scripts` and `docs` of the workspace at `root`,
/// but under these paths, each named and why:
/// - `docs/runs`: records of runs, kept as they were.
/// - `docs/handover`: records of handovers, kept as they were, including their patch and diff files of earlier code.
/// - `tests/ban/fixtures/line-cites`: the planted cites this check is held to.
/// - `tests/ban/src/lib.rs`, `tests/ban/tests/ban.rs`: this check's source and its control, which write the cites it refuses.
/// - `tools/decision-gate/src/main.rs` and `scripts/hooks/stop-message-check.py`: each plants a line cite to prove its own
///   check refuses one.
///
/// # Errors
/// As `line_cites_in_dir`.
pub fn line_cites_in_workspace(root: &Path) -> Result<Vec<Site>, Failure> {
    let skipped = vec![
        root.join("docs").join("runs"),
        root.join("docs").join("handover"),
        root.join("tests").join("ban").join("fixtures").join("line-cites"),
        root.join("tests").join("ban").join("src").join("lib.rs"),
        root.join("tests").join("ban").join("tests").join("ban.rs"),
        root.join("tools").join("decision-gate").join("src").join("main.rs"),
        root.join("scripts").join("hooks").join("stop-message-check.py"),
    ];
    let mut sites = Vec::new();
    for dir in ["crates", "tests", "tools", "scripts", "docs"] {
        sites.extend(line_cites_in_dir(&root.join(dir), root, &skipped)?);
    }
    Ok(sites)
}
