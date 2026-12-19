// Rust source as tokens, enough to find every struct, enum and union and the module it sits in. Comments, strings, raw
// strings, byte strings, char literals and lifetimes are read so that nothing inside them is taken for an item. A hand
// tokenizer, no regular expressions (rule 8).
use crate::refusal::Refusal;
use std::iter::Peekable;
use std::str::Chars;

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Token {
    Ident(String),
    Punct(char),
    Arrow,
    Literal,
    Lifetime,
}

fn is_ident_start(c: char) -> bool {
    c.is_alphabetic() || c == '_'
}

fn is_ident_continue(c: char) -> bool {
    c.is_alphanumeric() || c == '_'
}

fn unlexable(file: &str, why: &str) -> Refusal {
    Refusal::Unlexable { file: file.to_owned(), why: why.to_owned() }
}

fn line_comment(chars: &mut Peekable<Chars<'_>>) {
    for c in chars.by_ref() {
        if c == '\n' {
            break;
        }
    }
}

// After the opening `/*`. Block comments nest.
fn block_comment(file: &str, chars: &mut Peekable<Chars<'_>>) -> Result<(), Refusal> {
    let mut open = vec![()];
    loop {
        let Some(c) = chars.next() else {
            return Err(unlexable(file, "a block comment is not closed"));
        };
        if c == '/' && chars.next_if_eq(&'*').is_some() {
            open.push(());
        } else if c == '*' && chars.next_if_eq(&'/').is_some() && open.pop().is_some() && open.is_empty() {
            return Ok(());
        }
    }
}

// After the opening quote of a string with escapes.
fn string(file: &str, chars: &mut Peekable<Chars<'_>>) -> Result<(), Refusal> {
    loop {
        match chars.next() {
            None => return Err(unlexable(file, "a string is not closed")),
            Some('\\') => {
                if chars.next().is_none() {
                    return Err(unlexable(file, "a string ends in an escape"));
                }
            }
            Some('"') => return Ok(()),
            Some(_) => {}
        }
    }
}

// After an opening `'`: a char literal or a lifetime.
fn quote(file: &str, chars: &mut Peekable<Chars<'_>>) -> Result<Token, Refusal> {
    match chars.next() {
        None => Err(unlexable(file, "a quote ends the file")),
        Some('\\') => {
            if chars.next().is_none() {
                return Err(unlexable(file, "a char literal ends in an escape"));
            }
            for c in chars.by_ref() {
                if c == '\'' {
                    return Ok(Token::Literal);
                }
            }
            Err(unlexable(file, "a char literal is not closed"))
        }
        Some(first) => {
            if chars.next_if_eq(&'\'').is_some() {
                return Ok(Token::Literal);
            }
            if is_ident_start(first) {
                while chars.next_if(|c| is_ident_continue(*c)).is_some() {}
                return Ok(Token::Lifetime);
            }
            Err(unlexable(file, "a quote is neither a char literal nor a lifetime"))
        }
    }
}

// After `r`, `br` or `cr` when a `#` or `"` follows: a raw string, or with `r#` and a name, a raw identifier.
fn raw(file: &str, word: &str, chars: &mut Peekable<Chars<'_>>) -> Result<Token, Refusal> {
    let mut hashes = String::new();
    while chars.next_if_eq(&'#').is_some() {
        hashes.push('#');
    }
    if chars.next_if_eq(&'"').is_some() {
        let end = format!("\"{hashes}");
        let mut seen = String::new();
        for c in chars.by_ref() {
            seen.push(c);
            if seen.ends_with(&end) {
                return Ok(Token::Literal);
            }
        }
        return Err(unlexable(file, "a raw string is not closed"));
    }
    if word == "r" && hashes == "#" {
        let mut name = String::from("r#");
        while let Some(c) = chars.next_if(|c| is_ident_continue(*c)) {
            name.push(c);
        }
        if name != "r#" {
            return Ok(Token::Ident(name));
        }
    }
    Err(unlexable(file, "a raw prefix is followed by neither a string nor a name"))
}

fn word_token(file: &str, word: String, chars: &mut Peekable<Chars<'_>>) -> Result<Token, Refusal> {
    let next = chars.peek().copied();
    let raw_prefix = word == "r" || word == "br" || word == "cr";
    if raw_prefix && (next == Some('#') || next == Some('"')) {
        return raw(file, &word, chars);
    }
    if (word == "b" || word == "c") && next == Some('"') && chars.next_if_eq(&'"').is_some() {
        string(file, chars)?;
        return Ok(Token::Literal);
    }
    if word == "b" && next == Some('\'') && chars.next_if_eq(&'\'').is_some() {
        return quote(file, chars);
    }
    Ok(Token::Ident(word))
}

pub(crate) fn lex(file: &str, text: &str) -> Result<Vec<Token>, Refusal> {
    let mut tokens = Vec::new();
    let mut chars = text.chars().peekable();
    while let Some(c) = chars.next() {
        if c.is_whitespace() {
            continue;
        }
        if c == '/' && chars.next_if_eq(&'/').is_some() {
            line_comment(&mut chars);
        } else if c == '/' && chars.next_if_eq(&'*').is_some() {
            block_comment(file, &mut chars)?;
        } else if c == '"' {
            string(file, &mut chars)?;
            tokens.push(Token::Literal);
        } else if c == '\'' {
            tokens.push(quote(file, &mut chars)?);
        } else if c == '-' && chars.next_if_eq(&'>').is_some() {
            tokens.push(Token::Arrow);
        } else if is_ident_start(c) {
            let mut word = String::from(c);
            while let Some(n) = chars.next_if(|n| is_ident_continue(*n)) {
                word.push(n);
            }
            tokens.push(word_token(file, word, &mut chars)?);
        } else if c.is_ascii_digit() {
            while chars.next_if(|n| is_ident_continue(*n)).is_some() {}
            tokens.push(Token::Literal);
        } else {
            tokens.push(Token::Punct(c));
        }
    }
    Ok(tokens)
}
