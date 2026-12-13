//! Chinese rendering of the Rust Book's Listing and Note conventions.
//! Rewrite only the matched source ranges, keeping reference links, code,
//! and the rest of each Markdown chapter byte-for-byte intact.

use std::io;
use std::process::ExitCode;

use anyhow::{Context, Result};
use pulldown_cmark::{Event, Parser, Tag};

mod listing;
pub use listing::{Output, render_listings};

pub fn run(rewrite: impl Fn(&str) -> Result<String>) -> Result<ExitCode> {
    let mut args = std::env::args().skip(1);
    if args.next().as_deref() == Some("supports") {
        return Ok(if args.next().as_deref() == Some("html") {
            ExitCode::SUCCESS
        } else {
            ExitCode::FAILURE
        });
    }

    let (_, mut book) = mdbook_preprocessor::parse_input(io::stdin().lock())?;
    let mut result = Ok(());
    book.for_each_chapter_mut(|chapter| {
        if result.is_err() {
            return;
        }
        result = rewrite(&chapter.content)
            .map(|content| chapter.content = content)
            .with_context(|| chapter.name.clone());
    });
    result?;
    serde_json::to_writer(io::stdout().lock(), &book)?;
    Ok(ExitCode::SUCCESS)
}

pub fn render_notes(source: &str) -> String {
    let mut output = String::with_capacity(source.len());
    let mut cursor = 0;
    let mut events = Parser::new(source).into_offset_iter().peekable();
    while let Some((event, range)) = events.next() {
        if !matches!(event, Event::Start(Tag::BlockQuote(None))) || range.start < cursor {
            continue;
        }
        let quote = &source[range.clone()];
        // The book also uses a block quote starting with a heading for a
        // longer aside (for example, "栈与堆" in Chapter 4).
        let has_heading = matches!(events.peek(), Some((Event::Start(Tag::Heading { .. }), _)));
        if !has_heading && !quote.starts_with("> 注意：") {
            continue;
        }
        output.push_str(&source[cursor..range.start]);
        output.push_str("<section class=\"note\" role=\"note\">\n\n");
        for line in quote.lines() {
            output.push_str(
                line.strip_prefix("> ")
                    .or_else(|| line.strip_prefix('>'))
                    .unwrap_or(line),
            );
            output.push('\n');
        }
        output.push_str("\n</section>\n");
        cursor = range.end;
    }
    output.push_str(&source[cursor..]);
    output
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn notes_preserve_markdown_and_do_not_consume_adjacent_text() {
        let source = "> 注意：看 `F`。\n>\n> [文档][link]\n\n正文\n\n> 普通引文\n";
        assert_eq!(
            render_notes(source),
            "<section class=\"note\" role=\"note\">\n\n注意：看 `F`。\n\n[文档][link]\n\n</section>\n\n正文\n\n> 普通引文\n"
        );
    }

    #[test]
    fn titled_asides_keep_headings_and_code() {
        let src = "> ### 整型溢出\n>\n> ```rust\n> let x = 1;\n> ```\n";
        assert_eq!(
            render_notes(src),
            "<section class=\"note\" role=\"note\">\n\n### 整型溢出\n\n```rust\nlet x = 1;\n```\n\n</section>\n"
        );
    }

    #[test]
    fn skips_examples_in_code() {
        let src = "```md\n> 注意：\n<Listing number=\"1-1\">\n<figcaption>`x`</figcaption>\n```\n";
        assert_eq!(render_notes(src), src);
        assert_eq!(render_listings(src, Output::Html).unwrap(), src);
    }
}
