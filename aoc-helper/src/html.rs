use std::borrow::Cow;

use crate::Result;

pub(crate) fn prompt(html: &str) -> Result<String> {
    let mut text = Text::default();
    for article in html.split("<article class=\"day-desc\">").skip(1) {
        let (body, _) = article
            .split_once("</article>")
            .ok_or("incomplete puzzle article")?;
        text.article(body)?;
        text.break_lines(2);
    }
    if text.body.trim().is_empty() {
        return Err("AoC page has no puzzle description".into());
    }
    Ok(text.body)
}

#[derive(Default)]
struct Text {
    body: String,
    preformatted: bool,
    space: bool,
}

impl Text {
    fn article(&mut self, mut rest: &str) -> Result<()> {
        while let Some((text, tag)) = rest.split_once('<') {
            self.push_text(text);
            if let Some(comment) = tag.strip_prefix("!--") {
                (_, rest) = comment
                    .split_once("-->")
                    .ok_or("unterminated puzzle comment")?;
                continue;
            }
            let end = tag_end(tag).ok_or("unterminated puzzle tag")?;
            let name = tag[..end].split_ascii_whitespace().next().unwrap_or("");
            self.tag(name.trim_end_matches('/'));
            rest = &tag[end + 1..];
        }
        self.push_text(rest);
        self.preformatted = false;
        Ok(())
    }

    fn push_text(&mut self, text: &str) {
        let text = decode_entities(text);
        if self.preformatted {
            self.body.push_str(&text);
            return;
        }
        for ch in text.chars() {
            if ch.is_whitespace() {
                self.space = true;
            } else {
                if self.space && !self.body.is_empty() && !self.body.ends_with([' ', '\n']) {
                    self.body.push(' ');
                }
                self.body.push(ch);
                self.space = false;
            }
        }
    }

    fn tag(&mut self, name: &str) {
        match name {
            "br" => {
                self.body.push('\n');
                self.space = false;
            }
            "/pre" => {
                self.preformatted = false;
                self.break_lines(2);
            }
            _ if self.preformatted => {}
            "pre" => {
                self.break_lines(2);
                self.preformatted = true;
            }
            "li" => {
                self.break_lines(1);
                self.body.push_str("- ");
            }
            "/li" => self.break_lines(1),
            "p" | "/p" | "h2" | "/h2" | "h3" | "/h3" | "ul" | "/ul" | "ol" | "/ol"
            | "blockquote" | "/blockquote" => self.break_lines(2),
            _ => {}
        }
    }

    fn break_lines(&mut self, count: usize) {
        self.space = false;
        if !self.body.is_empty() {
            let trailing = self
                .body
                .bytes()
                .rev()
                .take_while(|&byte| byte == b'\n')
                .count();
            for _ in trailing..count {
                self.body.push('\n');
            }
        }
    }
}

fn tag_end(tag: &str) -> Option<usize> {
    let mut quote = None;
    for (index, byte) in tag.bytes().enumerate() {
        match (quote, byte) {
            (Some(open), close) if open == close => quote = None,
            (None, b'\'' | b'"') => quote = Some(byte),
            (None, b'>') => return Some(index),
            _ => {}
        }
    }
    None
}

pub(crate) fn decode_entities(text: &str) -> Cow<'_, str> {
    let Some((first, rest)) = text.split_once('&') else {
        return Cow::Borrowed(text);
    };
    let mut decoded = String::from(first);
    for chunk in rest.split('&') {
        if let Some((name, tail)) = chunk.split_once(';')
            && let Some(value) = entity(name)
        {
            decoded.push(value);
            decoded.push_str(tail);
        } else {
            decoded.push('&');
            decoded.push_str(chunk);
        }
    }
    Cow::Owned(decoded)
}

fn entity(name: &str) -> Option<char> {
    Some(match name {
        "amp" => '&',
        "lt" => '<',
        "gt" => '>',
        "quot" => '"',
        "apos" => '\'',
        "nbsp" => '\u{a0}',
        "ndash" => '–',
        "mdash" => '—',
        "hellip" => '…',
        "lsquo" => '‘',
        "rsquo" => '’',
        "ldquo" => '“',
        "rdquo" => '”',
        "times" => '×',
        "minus" => '−',
        _ => {
            let number = name.strip_prefix('#')?;
            let hex = number.strip_prefix(['x', 'X']);
            let value = match hex {
                Some(digits) => u32::from_str_radix(digits, 16),
                None => number.parse(),
            };
            char::from_u32(value.ok()?)?
        }
    })
}

#[cfg(test)]
mod tests {
    use super::prompt;

    #[test]
    fn keeps_both_articles_and_example_spacing() {
        let html = r#"
<nav>Navigation</nav>
<article class="day-desc">
    <h2>Day 1</h2>
    <p>Try <em title="a > b">this</em> <!-- ignored --> example.</p>
    <pre><code> &lt;A&gt;
  &#35;&#x42; &amp;lt;
</code></pre>
    <ul><li>First</li><li>Second</li></ul>
</article>
<p>Your puzzle answer was <code>42</code>.</p>
<article class="day-desc"><h2 id="part2">Part Two</h2><p>Try again.</p></article>
"#;
        let expected = "Day 1\n\nTry this example.\n\n <A>\n  #B &lt;\n\n- First\n- Second\n\nPart Two\n\nTry again.\n\n";
        assert_eq!(prompt(html).unwrap(), expected);
    }

    #[test]
    fn rejects_pages_without_puzzle_text() {
        assert!(prompt("<p>Please log in</p>").is_err());
        assert!(prompt("<article class=\"day-desc\">Incomplete").is_err());
    }
}
