use anyhow::{bail, Result};
pub enum Term {
    Content(String),
    Tag(String),
}
pub fn parse(query: &str) -> Result<Vec<Term>> {
    if query.len() > 4096 {
        bail!("搜索内容过长");
    }
    let mut chars = query.chars().peekable();
    let mut terms = Vec::new();
    while let Some(c) = chars.peek() {
        if c.is_whitespace() {
            chars.next();
            continue;
        }
        let tag = *c == '#';
        if tag {
            chars.next();
        }
        let quoted = chars.peek() == Some(&'"');
        if quoted {
            chars.next();
        }
        let mut value = String::new();
        let mut closed = !quoted;
        while let Some(c) = chars.peek().copied() {
            if quoted && c == '"' {
                chars.next();
                closed = true;
                break;
            }
            if !quoted && c.is_whitespace() {
                break;
            }
            value.push(c);
            chars.next();
        }
        if !closed {
            bail!("搜索引号未闭合");
        }
        if value.is_empty() {
            bail!("标签或搜索词不能为空");
        }
        terms.push(if tag {
            Term::Tag(value.to_lowercase())
        } else {
            Term::Content(value.to_lowercase())
        });
    }
    Ok(terms)
}
