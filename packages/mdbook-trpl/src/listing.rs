use std::fmt::Write;

use anyhow::{Result, bail, ensure};
use html_escape::{decode_html_entities, encode_text};
use pulldown_cmark::{Event, Parser, Tag, TagEnd, html};
use quick_xml::events::BytesStart;

#[derive(Clone, Copy, PartialEq)]
pub enum Output {
    Html,
    Markdown,
}

#[derive(Default)]
struct Listing {
    number: Option<String>,
    file: Option<String>,
    caption: Option<String>,
}

impl Listing {
    fn parse(tag: &str) -> Result<Self> {
        // Parse just the attributes. Captions can contain Rust syntax like
        // `&str`, `Vec<T>`, and double quotes inside single-quoted attributes.
        let mut listing = Self::default();
        let start = BytesStart::from_content(&tag[1..tag.len() - 1], "Listing".len());
        for attr in start.attributes() {
            let attr = attr?;
            let value = decode_html_entities(&attr.value).into_owned();
            match attr.key.as_ref() {
                "number" => {
                    ensure!(
                        value.split_once('-').is_some_and(
                            |(ch, n)| ch.parse::<u32>().is_ok() && n.parse::<u32>().is_ok()
                        ),
                        "无效的示例编号 {value}"
                    );
                    listing.number = Some(value);
                }
                "caption" => listing.caption = Some(value),
                "file-name" => listing.file = Some(value),
                name => bail!("未知的 Listing 属性 {}", name),
            }
        }
        Ok(listing)
    }

    fn open(&self, out: &mut String, mode: Output) -> Result<()> {
        if mode == Output::Html {
            out.push_str("<figure class=\"listing\"");
            if let Some(n) = &self.number {
                write!(out, " id=\"listing-{n}\"")?;
            }
            out.push('>');
        }
        if let Some(file) = &self.file {
            match mode {
                Output::Html => write!(
                    out,
                    "<span class=\"file-name\">文件名：{}</span>",
                    encode_text(file)
                )?,
                Output::Markdown => write!(out, "文件名：{file}")?,
            }
        }
        Ok(())
    }

    fn close(&self, out: &mut String, mode: Output) -> Result<()> {
        if self.number.is_some() || self.caption.is_some() {
            if mode == Output::Html {
                out.push_str("<figcaption>");
            }
            if let Some(n) = &self.number {
                match mode {
                    Output::Html => write!(out, "<a href=\"#listing-{n}\">示例 {n}</a>")?,
                    Output::Markdown => write!(out, "示例 {n}")?,
                }
                if self.caption.is_some() {
                    out.push('：');
                }
            }
            if let Some(caption) = &self.caption {
                match mode {
                    Output::Html => inline_html(out, caption),
                    Output::Markdown => out.push_str(caption),
                }
            }
            if mode == Output::Html {
                out.push_str("</figcaption>");
            }
        }
        if mode == Output::Html {
            out.push_str("</figure>");
        }
        Ok(())
    }
}

fn inline_html(out: &mut String, caption: &str) {
    html::push_html(
        out,
        Parser::new(caption).filter(|event| {
            !matches!(
                event,
                Event::Start(Tag::Paragraph) | Event::End(TagEnd::Paragraph)
            )
        }),
    );
}

pub fn render_listings(source: &str, mode: Output) -> Result<String> {
    let mut out = String::with_capacity(source.len());
    let mut current: Option<Listing> = None;
    let mut cursor = 0;
    for (event, range) in Parser::new(source).into_offset_iter() {
        let Event::Html(_) = event else { continue };
        let tag = source[range.clone()].trim_end();
        if tag.starts_with("<Listing ") && tag.ends_with('>') {
            ensure!(current.is_none(), "Listing 不能嵌套");
            let listing = Listing::parse(tag)?;
            out.push_str(&source[cursor..range.start]);
            listing.open(&mut out, mode)?;
            current = Some(listing);
        } else if tag == "</Listing>" {
            let Some(listing) = current.take() else {
                bail!("多余的 </Listing>")
            };
            out.push_str(&source[cursor..range.start]);
            listing.close(&mut out, mode)?;
        } else if mode == Output::Html
            && let Some(caption) = tag
                .strip_prefix("<figcaption>")
                .and_then(|s| s.strip_suffix("</figcaption>"))
        {
            // Figure captions may also contain inline Markdown.
            out.push_str(&source[cursor..range.start]);
            out.push_str("<figcaption>");
            inline_html(&mut out, caption);
            out.push_str("</figcaption>");
        } else {
            continue;
        }
        cursor = range.start + tag.len();
    }
    ensure!(current.is_none(), "缺少 </Listing>");
    out.push_str(&source[cursor..]);
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "<Listing number=\"2-1\" caption='返回 `Vec<T>` 和 `\"hi\"`' file-name=\"src/main.rs\">\n\n```rust\nfn main() {}\n```\n\n</Listing>\n";

    #[test]
    fn renders_linked_caption_and_preserves_rust() -> Result<()> {
        let out = render_listings(EXAMPLE, Output::Html)?;
        assert!(out.starts_with("<figure class=\"listing\" id=\"listing-2-1\"><span class=\"file-name\">文件名：src/main.rs</span>"));
        assert!(out.contains("<figcaption><a href=\"#listing-2-1\">示例 2-1</a>：返回 <code>Vec&lt;T&gt;</code> 和 <code>\"hi\"</code></figcaption></figure>"));
        assert!(out.contains("```rust\nfn main() {}\n```"));
        Ok(())
    }

    #[test]
    fn markdown_for_epub() -> Result<()> {
        assert_eq!(
            render_listings(EXAMPLE, Output::Markdown)?,
            "文件名：src/main.rs\n\n```rust\nfn main() {}\n```\n\n示例 2-1：返回 `Vec<T>` 和 `\"hi\"`\n"
        );
        Ok(())
    }

    #[test]
    fn renders_figure_caption_with_mixed_markup() -> Result<()> {
        let src = "<figcaption>图 1-1：`x` 与 <code>Vec&lt;T&gt;</code></figcaption>";
        assert_eq!(
            render_listings(src, Output::Html)?,
            "<figcaption>图 1-1：<code>x</code> 与 <code>Vec&lt;T&gt;</code></figcaption>"
        );
        Ok(())
    }

    #[test]
    fn quoted_filename_only() -> Result<()> {
        let src = "> <Listing file-name=\"src/main.rs\">\n>\n> ```\n> ...\n> ```\n>\n> </Listing>";
        let out = render_listings(src, Output::Html)?;
        assert!(out.starts_with("> <figure class=\"listing\"><span"));
        assert!(out.ends_with("> </figure>"));
        assert!(!out.contains("figcaption"));
        Ok(())
    }

    #[test]
    fn rejects_malformed_listings() {
        for src in [
            "<Listing number=\"1-2\">",
            "</Listing>",
            "<Listing file=\"src\">\n\n</Listing>",
            "<Listing number=\"1-2\">\n\n<Listing number=\"1-3\">\n\n</Listing>",
        ] {
            assert!(render_listings(src, Output::Html).is_err());
        }
    }
}
