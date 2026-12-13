//! Check the actual book, including listings inside titled block quotes.
use std::{collections::HashSet, fs, path::PathBuf};

use anyhow::{Context, Result, ensure};
use mdbook_trpl::{Output, render_listings, render_notes};
use pulldown_cmark::{Event, Parser, Tag, TagEnd};

const SUMMARY: &str = include_str!("../../../src/SUMMARY.md");

fn chapters(summary: &str) -> impl Iterator<Item = String> {
    Parser::new(summary).filter_map(|event| match event {
        Event::Start(Tag::Link { dest_url, .. }) if dest_url.ends_with(".md") => {
            Some(dest_url.into_string())
        }
        _ => None,
    })
}

fn code_blocks(text: &str) -> Vec<String> {
    let mut blocks = Vec::new();
    let mut inside = false;
    for event in Parser::new(text) {
        match event {
            Event::Start(Tag::CodeBlock(_)) => {
                blocks.push(String::new());
                inside = true;
            }
            Event::Text(t) if inside => blocks.last_mut().unwrap().push_str(&t),
            Event::End(TagEnd::CodeBlock) => inside = false,
            _ => {}
        }
    }
    blocks
}

#[test]
fn both_formats_keep_the_code_and_html_anchors_are_unique() -> Result<()> {
    let mut anchors = HashSet::new();
    for chapter in chapters(SUMMARY) {
        let src = fs::read_to_string(PathBuf::from("../../src").join(&chapter))?;
        let before = code_blocks(&src);
        let web = render_listings(&render_notes(&src), Output::Html).context(chapter.clone())?;
        let epub = render_listings(&src, Output::Markdown).context(chapter.clone())?;
        for output in [&web, &epub] {
            ensure!(
                !output.contains("<Listing ") && !output.contains("</Listing>"),
                "{chapter}: 未处理的示例标记"
            );
            assert_eq!(before, code_blocks(output), "{chapter}: 代码块被修改");
        }
        for suffix in web.split("id=\"listing-").skip(1) {
            let n = suffix.split('"').next().unwrap();
            ensure!(
                anchors.insert(n.to_owned()),
                "{chapter}: 重复的示例编号 {n}"
            );
            ensure!(
                web.contains(&format!("href=\"#listing-{n}\"")),
                "{chapter}: 示例 {n} 缺少链接"
            );
            ensure!(
                epub.contains(&format!("示例 {n}：")),
                "{chapter}: EPUB 缺少示例 {n} 的说明"
            );
        }
    }
    ensure!(!anchors.is_empty(), "未在目录中找到任何编号示例");
    Ok(())
}

// Use the same renderer for both inputs. The opening line has the id and
// filename but no caption, so translation and attribute order don't matter.
fn listing_headers(text: &str) -> Result<Vec<String>> {
    Ok(render_listings(text, Output::Html)?
        .lines()
        .filter(|line| line.contains("<figure class=\"listing\""))
        .map(str::to_owned)
        .collect())
}

fn includes(text: &str) -> Vec<&str> {
    text.lines()
        .map(str::trim)
        .filter(|line| line.contains("{{#include ") || line.contains("{{#rustdoc_include "))
        .collect()
}

#[test]
#[ignore = "requires a checkout of rust-lang/book"]
fn matches_upstream_chapters_listings_and_includes() -> Result<()> {
    let root = std::env::var_os("TRPL_UPSTREAM")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("../../../book"));
    let summary = fs::read_to_string(root.join("src/SUMMARY.md"))?;
    assert_eq!(
        chapters(&summary).collect::<Vec<_>>(),
        chapters(SUMMARY).collect::<Vec<_>>()
    );
    for chapter in chapters(SUMMARY) {
        let en = fs::read_to_string(root.join("src").join(&chapter)).context(chapter.clone())?;
        let zh = fs::read_to_string(PathBuf::from("../../src").join(&chapter))?;
        assert_eq!(listing_headers(&en)?, listing_headers(&zh)?, "{chapter}");
        assert_eq!(includes(&en), includes(&zh), "{chapter}");
    }
    Ok(())
}
