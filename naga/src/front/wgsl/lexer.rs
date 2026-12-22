//! The WGSL lexer.

#[derive(Debug, PartialEq, Eq)]
pub enum Token<'a> {
    Word(&'a str),
    Number(u32),
    Symbol(char),
}

/// Return the next token of `input` and the rest, or `None` at the end or on a bad number.
pub fn next(input: &str) -> Option<(Token<'_>, &str)> {
    let input = input.trim_start();
    let first = input.chars().next()?;
    if let Some(hex) = input.strip_prefix("0x").or_else(|| input.strip_prefix("0X")) {
        let end = hex.find(|c: char| !c.is_ascii_hexdigit()).unwrap_or(hex.len());
        return Some((Token::Number(u32::from_str_radix(&hex[..end], 16).ok()?), &hex[end..]));
    }
    if first.is_ascii_digit() {
        let end = input.find(|c: char| !c.is_ascii_digit()).unwrap_or(input.len());
        return Some((Token::Number(input[..end].parse().ok()?), &input[end..]));
    }
    if first.is_ascii_alphabetic() || first == '_' {
        let end = input
            .find(|c: char| !c.is_ascii_alphanumeric() && c != '_')
            .unwrap_or(input.len());
        return Some((Token::Word(&input[..end]), &input[end..]));
    }
    Some((Token::Symbol(first), &input[first.len_utf8()..]))
}
