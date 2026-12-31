// The engine's own type list (compile proof): every struct, enum and union in a crate's source, with the module path it is
// named by and its shape. Read from the source on every build, never kept by hand, so a new type is in the list the
// moment it is written.
use crate::lex::{Token, lex};
use crate::refusal::{Refusal, ShapeReason};
use std::fs;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Visibility {
    Public,
    Restricted,
    Private,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Shape {
    Tuple { fields: usize },
    Braced { fields: Vec<String> },
    Enum { variants: Vec<String> },
    Unsealable(ShapeReason),
}

#[derive(Debug, Clone)]
pub(crate) struct TypeDecl {
    pub(crate) path: String,
    pub(crate) visibility: Visibility,
    pub(crate) nameable: bool,
    pub(crate) shape: Shape,
    pub(crate) params: Params,
}

// A type's parameters, none with a bound: its lifetimes, each named anew in its place (`'l0`, `'l1`), and the names of its
// type parameters: `Act<'a, C>` holds ["'l0"] and ["C"]. A program declares each as a parameter of its own function, so it
// says for every lifetime and every type what it says for a type with none.
#[derive(Debug, Clone)]
pub(crate) struct Params {
    pub(crate) lifetimes: Vec<String>,
    pub(crate) types: Vec<String>,
}

impl Params {
    fn none() -> Self {
        Self { lifetimes: Vec::new(), types: Vec::new() }
    }

    // Every parameter in the order a type's arguments are written, lifetimes first (`<'l0, C>`); empty when it has none.
    pub(crate) fn args(&self) -> String {
        let all: Vec<&str> = self.lifetimes.iter().chain(&self.types).map(String::as_str).collect();
        if all.is_empty() { String::new() } else { format!("<{}>", all.join(", ")) }
    }
}

#[derive(Debug, Clone)]
enum ItemKind {
    Struct,
    Enum,
    Union,
}

#[derive(Debug)]
enum Frame {
    Module(String),
    Block,
}

fn rs_files(dir: &Path, found: &mut Vec<PathBuf>) -> Result<(), Refusal> {
    let what = dir.display().to_string();
    let entries = fs::read_dir(dir).map_err(|e| Refusal::io(&what, &e))?;
    for entry in entries {
        let path = entry.map_err(|e| Refusal::io(&what, &e))?.path();
        if path.is_dir() {
            rs_files(&path, found)?;
        } else if path.extension().and_then(|e| e.to_str()) == Some("rs") {
            found.push(path);
        }
    }
    Ok(())
}

// src/lib.rs is the crate root; src/a.rs and src/a/mod.rs are module a; src/a/b.rs is a::b.
fn file_modules(src: &Path, file: &Path) -> Result<Vec<String>, Refusal> {
    let relative = file.strip_prefix(src).map_err(|e| Refusal::CrateUnreadable {
        dir: src.display().to_string(),
        why: format!("{} is outside src: {e}", file.display()),
    })?;
    let mut parts: Vec<String> = relative.components().map(|c| c.as_os_str().to_string_lossy().into_owned()).collect();
    let Some(last) = parts.pop() else {
        return Ok(parts);
    };
    let Some(stem) = last.strip_suffix(".rs") else {
        return Err(Refusal::CrateUnreadable {
            dir: src.display().to_string(),
            why: format!("{} is not a .rs file", file.display()),
        });
    };
    if !(stem == "mod" || (stem == "lib" && parts.is_empty())) {
        parts.push(stem.to_owned());
    }
    Ok(parts)
}

pub(crate) fn scan(krate: &str, dir: &Path) -> Result<Vec<TypeDecl>, Refusal> {
    let src = dir.join("src");
    let mut files = Vec::new();
    rs_files(&src, &mut files)?;
    files.sort();
    let mut decls = Vec::new();
    for file in files {
        // A binary's main.rs is not in the crate's library, so no program built against the library can name its types.
        if file.file_name().and_then(|name| name.to_str()) == Some("main.rs") {
            continue;
        }
        let shown = file.display().to_string();
        let modules = file_modules(&src, &file)?;
        let text = fs::read_to_string(&file).map_err(|e| Refusal::io(&shown, &e))?;
        let tokens = lex(&shown, &text)?;
        items(krate, &shown, &modules, &tokens, &mut decls)?;
    }
    Ok(decls)
}

const BRACKETS: [(char, char); 3] = [('(', ')'), ('[', ']'), ('{', '}')];

// The closing bracket of an opening one; a char that opens no bracket has none.
fn closer(open: char) -> Option<char> {
    BRACKETS.iter().find(|(o, _)| *o == open).map(|(_, close)| *close)
}

// After an opening bracket: what lies inside, and what follows its matching close.
fn group<'t>(file: &str, outer: char, after_open: &'t [Token]) -> Result<(&'t [Token], &'t [Token]), Refusal> {
    let unbalanced = || Refusal::Unbalanced { file: file.to_owned() };
    let mut open: Vec<char> = Vec::new();
    for (at, token) in after_open.iter().enumerate() {
        let Token::Punct(c) = token else {
            continue;
        };
        if let Some(close) = closer(*c) {
            open.push(close);
            continue;
        }
        if open.pop_if(|top| *top == *c).is_some() {
            continue;
        }
        if open.is_empty() && *c == outer {
            let (inside, from_close) = after_open.split_at_checked(at).ok_or_else(unbalanced)?;
            let (_close, after) = from_close.split_first().ok_or_else(unbalanced)?;
            return Ok((inside, after));
        }
        if *c == ')' || *c == ']' || *c == '}' {
            return Err(unbalanced());
        }
    }
    Err(unbalanced())
}

// The comma-separated parts of a group's inside, commas inside brackets and angle brackets not counted.
fn split_top(inside: &[Token]) -> Vec<Vec<Token>> {
    let mut parts = Vec::new();
    let mut part = Vec::new();
    let mut open: Vec<char> = Vec::new();
    for token in inside {
        match token {
            Token::Punct(',') if open.is_empty() => {
                parts.push(std::mem::take(&mut part));
                continue;
            }
            Token::Punct('<') => open.push('>'),
            Token::Punct(c) => {
                if let Some(close) = closer(*c) {
                    open.push(close);
                } else if let Some(closed) = open.pop_if(|top| *top == *c) {
                    part.push(Token::Punct(closed));
                    continue;
                }
            }
            Token::Ident(_) | Token::Arrow | Token::Literal | Token::Lifetime => {}
        }
        part.push(token.clone());
    }
    parts.push(part);
    parts.into_iter().filter(|p| !p.is_empty()).collect()
}

// A field or variant with its attributes and visibility taken off.
fn bare<'t>(file: &str, mut part: &'t [Token]) -> Result<&'t [Token], Refusal> {
    loop {
        if let [Token::Punct('#'), Token::Punct('['), rest @ ..] = part {
            part = group(file, ']', rest)?.1;
            continue;
        }
        if let [Token::Ident(word), rest @ ..] = part
            && word == "pub"
        {
            part = match rest {
                [Token::Punct('('), inside @ ..] => group(file, ')', inside)?.1,
                [] | [Token::Ident(_) | Token::Punct(_) | Token::Arrow | Token::Literal | Token::Lifetime, ..] => rest,
            };
            continue;
        }
        return Ok(part);
    }
}

// Whether a field or variant is in the build the programs meet. Each crate is built with no feature (corpus.rs, `cargo build
// --lib`), so one under `#[cfg(feature = "...")]` is not; one under any other `cfg` is a shape the scanner does not read.
fn in_build(file: &str, mut part: &[Token]) -> Result<Result<bool, ShapeReason>, Refusal> {
    let mut built = true;
    while let [Token::Punct('#'), Token::Punct('['), rest @ ..] = part {
        let (inside, after) = group(file, ']', rest)?;
        match inside {
            [Token::Ident(word), Token::Punct('('), Token::Ident(key), Token::Punct('='), Token::Literal, Token::Punct(')')]
                if word == "cfg" && key == "feature" =>
            {
                built = false;
            }
            [Token::Ident(word), ..] if word == "cfg" => return Ok(Err(ShapeReason::CfgUnread)),
            [..] => {}
        }
        part = after;
    }
    Ok(Ok(built))
}

// Each field's name, or the reason the struct is unsealable when a field has none the scanner can read.
fn field_names(file: &str, parts: &[Vec<Token>]) -> Result<Result<Vec<String>, ShapeReason>, Refusal> {
    let mut names = Vec::new();
    for part in parts {
        match in_build(file, part)? {
            Err(why) => return Ok(Err(why)),
            Ok(false) => continue,
            Ok(true) => {}
        }
        let [Token::Ident(name), Token::Punct(':'), ..] = bare(file, part)? else {
            return Ok(Err(ShapeReason::FieldUnreadable));
        };
        names.push(name.clone());
    }
    Ok(Ok(names))
}

fn variant_names(file: &str, parts: &[Vec<Token>]) -> Result<Result<Vec<String>, ShapeReason>, Refusal> {
    let mut names = Vec::new();
    for part in parts {
        match in_build(file, part)? {
            Err(why) => return Ok(Err(why)),
            Ok(false) => continue,
            Ok(true) => {}
        }
        let [Token::Ident(name), ..] = bare(file, part)? else {
            return Ok(Err(ShapeReason::FieldUnreadable));
        };
        names.push(name.clone());
    }
    Ok(Ok(names))
}

fn is_word(token: Option<&Token>, word: &str) -> bool {
    matches!(token, Some(Token::Ident(w)) if w == word)
}

// The shape after `struct Name` or `enum Name`, and the tokens after the item's body.
fn shape<'t>(file: &str, kind: ItemKind, after_name: &'t [Token]) -> Result<(Shape, &'t [Token], Params), Refusal> {
    let Some((params, after_params)) = params(after_name) else {
        return Ok((Shape::Unsealable(ShapeReason::Generic), after_name, Params::none()));
    };
    let (found, after) = body(file, kind, after_params)?;
    Ok((found, after, params))
}

// The parameters after a type's name and the tokens after them: none when it has none; `None` when it has a bound, a
// const, a lifetime after a type parameter or a `where` clause, which the generator does not write a program for. A type
// parameter's default (`M = Lent`) is read past: the programs declare the parameter, so they hold for every argument.
fn params(after_name: &[Token]) -> Option<(Params, &[Token])> {
    let mut found = Params::none();
    if is_word(after_name.first(), "where") {
        return None;
    }
    let [Token::Punct('<'), first @ ..] = after_name else {
        return Some((found, after_name));
    };
    let mut rest = first;
    loop {
        let (after, closed) = match rest {
            [Token::Lifetime, Token::Punct(c @ (',' | '>')), after @ ..] if found.types.is_empty() => {
                found.lifetimes.push(format!("'l{}", found.lifetimes.len()));
                (after, *c == '>')
            }
            [Token::Ident(name), Token::Punct(c @ (',' | '>')), after @ ..] if name != "const" => {
                found.types.push(name.clone());
                (after, *c == '>')
            }
            [Token::Ident(name), Token::Punct('='), default @ ..] if name != "const" => {
                found.types.push(name.clone());
                past_default(default)?
            }
            _ => return None,
        };
        if closed {
            return Some((found, after));
        }
        rest = after;
    }
}

// The tokens after a type parameter's default and whether it closed the parameters: the default runs to the first `,` or
// `>` outside its own angle brackets. `None` when nothing closes it.
fn past_default(default: &[Token]) -> Option<(&[Token], bool)> {
    let mut depth = 0_usize;
    for (at, token) in default.iter().enumerate() {
        match token {
            Token::Punct('<') => depth = depth.checked_add(1)?,
            Token::Punct('>') if depth > 0 => depth = depth.checked_sub(1)?,
            Token::Punct(c @ (',' | '>')) if depth == 0 => return Some((default.get(at.checked_add(1)?..)?, *c == '>')),
            Token::Ident(_) | Token::Punct(_) | Token::Arrow | Token::Literal | Token::Lifetime => {}
        }
    }
    None
}

// The shape after `struct Name` or `enum Name` and its parameters, and the tokens after the item's body.
fn body<'t>(file: &str, kind: ItemKind, after_name: &'t [Token]) -> Result<(Shape, &'t [Token]), Refusal> {
    match (kind, after_name) {
        (ItemKind::Union, _) => Ok((Shape::Unsealable(ShapeReason::Union), after_name)),
        (ItemKind::Struct, [Token::Punct(';'), rest @ ..]) => Ok((Shape::Unsealable(ShapeReason::UnitStruct), rest)),
        (ItemKind::Struct, [Token::Punct('('), rest @ ..]) => {
            let (inside, after) = group(file, ')', rest)?;
            let fields = split_top(inside).len();
            let found = if fields == 0 { Shape::Unsealable(ShapeReason::NoFields) } else { Shape::Tuple { fields } };
            Ok((found, after))
        }
        (ItemKind::Struct, [Token::Punct('{'), rest @ ..]) => {
            let (inside, after) = group(file, '}', rest)?;
            let found = match field_names(file, &split_top(inside))? {
                Err(why) => Shape::Unsealable(why),
                Ok(fields) if fields.is_empty() => Shape::Unsealable(ShapeReason::NoFields),
                Ok(fields) => Shape::Braced { fields },
            };
            Ok((found, after))
        }
        (ItemKind::Enum, [Token::Punct('{'), rest @ ..]) => {
            let (inside, after) = group(file, '}', rest)?;
            let found = match variant_names(file, &split_top(inside))? {
                Err(why) => Shape::Unsealable(why),
                Ok(variants) if variants.is_empty() => Shape::Unsealable(ShapeReason::NoVariants),
                Ok(variants) => Shape::Enum { variants },
            };
            Ok((found, after))
        }
        (ItemKind::Struct | ItemKind::Enum, _) => Ok((Shape::Unsealable(ShapeReason::FieldUnreadable), after_name)),
    }
}

fn items(krate: &str, file: &str, modules: &[String], tokens: &[Token], decls: &mut Vec<TypeDecl>) -> Result<(), Refusal> {
    let mut frames: Vec<Frame> = Vec::new();
    let mut visibility = Visibility::Private;
    let mut test_only = false;
    let mut rest: &[Token] = tokens;
    while let Some((head, tail)) = rest.split_first() {
        rest = tail;
        // An attribute is read whole: `#[cfg(test)]` marks the item it precedes as outside the library build.
        if matches!(head, Token::Punct('#')) {
            if let [Token::Punct('['), after @ ..] = rest {
                let (inside, after_attribute) = group(file, ']', after)?;
                if cfg_test(inside) {
                    test_only = true;
                }
                rest = after_attribute;
            }
            continue;
        }
        // A `macro_rules!` body is a template, not types: skip it so its placeholders are never read as types.
        if is_word(Some(head), "macro_rules") {
            if let [Token::Punct('!'), Token::Ident(_), Token::Punct('{'), after @ ..] = rest {
                rest = group(file, '}', after)?.1;
            }
            continue;
        }
        // A macro invocation writes real types from the one list it is given: read those types, never the template.
        if let Token::Ident(name) = head
            && matches!(rest.first(), Some(Token::Punct('!')))
            && let Some(after_bang) = rest.get(1..)
            && frames.iter().all(|frame| matches!(frame, Frame::Module(_)))
            && let Some(args) = macro_args(file, after_bang)?
        {
            written(decls, krate, file, modules, &frames, name, args.inside)?;
            rest = args.after;
            visibility = Visibility::Private;
            continue;
        }
        let kind = match head {
            Token::Ident(word) if word == "pub" => {
                if let [Token::Punct('('), after @ ..] = tail {
                    rest = group(file, ')', after)?.1;
                    visibility = Visibility::Restricted;
                } else {
                    visibility = Visibility::Public;
                }
                continue;
            }
            Token::Ident(word) if word == "struct" => Some(ItemKind::Struct),
            Token::Ident(word) if word == "enum" => Some(ItemKind::Enum),
            Token::Ident(word) if word == "union" && matches!(tail.first(), Some(Token::Ident(_))) => Some(ItemKind::Union),
            Token::Ident(word) if word == "mod" => {
                if let [Token::Ident(name), Token::Punct('{'), after @ ..] = tail {
                    if test_only {
                        rest = group(file, '}', after)?.1;
                        test_only = false;
                    } else {
                        frames.push(Frame::Module(name.clone()));
                        rest = after;
                    }
                }
                None
            }
            Token::Punct('{') => {
                frames.push(Frame::Block);
                None
            }
            Token::Punct('}') => {
                if frames.pop().is_none() {
                    return Err(Refusal::Unbalanced { file: file.to_owned() });
                }
                None
            }
            Token::Ident(_) | Token::Punct(_) | Token::Arrow | Token::Literal | Token::Lifetime => None,
        };
        if let Some(kind) = kind {
            let mut path: Vec<String> = vec![krate.to_owned()];
            path.extend(modules.iter().cloned());
            let mut nameable = true;
            for frame in &frames {
                match frame {
                    Frame::Module(name) => path.push(name.clone()),
                    Frame::Block => nameable = false,
                }
            }
            let (found, after, params) = if let [Token::Ident(name), after_name @ ..] = tail {
                path.push(name.clone());
                shape(file, kind, after_name)?
            } else {
                path.push(String::from("<unnamed>"));
                (Shape::Unsealable(ShapeReason::NameNotIdentifier), tail, Params::none())
            };
            if test_only {
                rest = after;
            } else {
                decls.push(TypeDecl { path: path.join("::"), visibility, nameable, shape: found, params });
                rest = after;
            }
            test_only = false;
        }
        visibility = Visibility::Private;
    }
    if frames.is_empty() { Ok(()) } else { Err(Refusal::Unbalanced { file: file.to_owned() }) }
}

// Whether an attribute's inside names `cfg` with `test`: the item it holds is outside the library build.
fn cfg_test(inside: &[Token]) -> bool {
    inside.iter().any(|token| matches!(token, Token::Ident(word) if word == "cfg"))
        && inside.iter().any(|token| matches!(token, Token::Ident(word) if word == "test"))
}

// The tokens inside a macro invocation's one argument group and the tokens after it.
struct MacroArgs<'t> {
    inside: &'t [Token],
    after: &'t [Token],
}

fn macro_args<'t>(file: &str, after_bang: &'t [Token]) -> Result<Option<MacroArgs<'t>>, Refusal> {
    if let [Token::Punct('('), rest @ ..] = after_bang {
        let (inside, after) = group(file, ')', rest)?;
        return Ok(Some(MacroArgs { inside, after }));
    }
    if let [Token::Punct('{'), rest @ ..] = after_bang {
        let (inside, after) = group(file, '}', rest)?;
        return Ok(Some(MacroArgs { inside, after }));
    }
    if let [Token::Punct('['), rest @ ..] = after_bang {
        let (inside, after) = group(file, ']', rest)?;
        return Ok(Some(MacroArgs { inside, after }));
    }
    Ok(None)
}

// The types the macro `name` writes from the list `inside`; none for a macro that writes no type.
fn written(decls: &mut Vec<TypeDecl>, krate: &str, file: &str, modules: &[String], frames: &[Frame], name: &str, inside: &[Token]) -> Result<(), Refusal> {
    if name == "tables" {
        emit(decls, krate, modules, frames, "Table", Shape::Enum { variants: leading_variants(file, inside)? }, Params::none());
    } else if name == "spans" {
        for span in span_names(inside) {
            emit(decls, krate, modules, frames, &span, Shape::Braced { fields: vec![String::from("start"), String::from("end")] }, Params::none());
        }
    } else if name == "routes" {
        let mut params = Params::none();
        params.lifetimes.push(String::from("'l0"));
        emit(decls, krate, modules, frames, "Route", Shape::Enum { variants: leading_variants(file, inside)? }, params);
    } else if name == "flags" {
        emit(decls, krate, modules, frames, "Flag", Shape::Enum { variants: leading_variants(file, inside)? }, Params::none());
    } else if name == "verbs" {
        if let Some((asks, variants)) = verbs_case(file, inside)? {
            emit(decls, krate, modules, frames, &asks, Shape::Enum { variants }, Params::none());
        }
    } else if name == "numbered"
        && let Some((case, variants)) = numbered_case(inside)
    {
        emit(decls, krate, modules, frames, &case, Shape::Enum { variants }, Params::none());
    }
    Ok(())
}

// A public type a macro writes at this module's path.
fn emit(decls: &mut Vec<TypeDecl>, krate: &str, modules: &[String], frames: &[Frame], name: &str, shape: Shape, params: Params) {
    let mut path: Vec<String> = vec![krate.to_owned()];
    path.extend(modules.iter().cloned());
    for frame in frames {
        if let Frame::Module(module) = frame {
            path.push(module.clone());
        }
    }
    path.push(name.to_owned());
    decls.push(TypeDecl { path: path.join("::"), visibility: Visibility::Public, nameable: true, shape, params });
}

// The enum name and braced variants of a `verbs!` invocation: `$asks:ident { ... }`.
fn verbs_case(file: &str, inside: &[Token]) -> Result<Option<(String, Vec<String>)>, Refusal> {
    if let [Token::Ident(name), Token::Punct('{'), rest @ ..] = inside {
        let (body, after) = group(file, '}', rest)?;
        if after.is_empty() {
            return Ok(Some((name.clone(), leading_variants(file, body)?)));
        }
    }
    Ok(None)
}

// Each entry's leading identifier, its attributes taken off: the variants of a `tables!`, `routes!`, `flags!` or `verbs!` list.
fn leading_variants(file: &str, inside: &[Token]) -> Result<Vec<String>, Refusal> {
    let mut variants = Vec::new();
    for part in split_top(inside) {
        if let [Token::Ident(name), ..] = bare(file, &part)? {
            variants.push(name.clone());
        }
    }
    Ok(variants)
}

// Each `$span by ...` entry's span: the identifier just before `by`.
fn span_names(inside: &[Token]) -> Vec<String> {
    let mut names = Vec::new();
    for (at, token) in inside.iter().enumerate() {
        if matches!(token, Token::Ident(word) if word == "by")
            && let Some(Token::Ident(name)) = at.checked_sub(1).and_then(|before| inside.get(before))
        {
            names.push(name.clone());
        }
    }
    names
}

// The case enum a `numbered!(data ..)` writes and its variants: the type's name is the third entry, and each `as $case`
// after it is one variant. `None` for the plain form, whose type is declared by hand.
fn numbered_case(inside: &[Token]) -> Option<(String, Vec<String>)> {
    let parts = split_top(inside);
    let data = matches!(parts.first().and_then(|part| part.first()), Some(Token::Ident(word)) if word == "data");
    if !data {
        return None;
    }
    let Some([Token::Ident(case)]) = parts.get(2).map(Vec::as_slice) else {
        return None;
    };
    let mut variants = Vec::new();
    if let Some(tail) = parts.get(4..) {
        for part in tail {
            for (at, token) in part.iter().enumerate() {
                if matches!(token, Token::Ident(word) if word == "as")
                    && let Some(Token::Ident(name)) = at.checked_add(1).and_then(|next| part.get(next))
                {
                    variants.push(name.clone());
                }
            }
        }
    }
    Some((case.clone(), variants))
}
