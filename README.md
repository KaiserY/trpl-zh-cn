# Rust 程序设计语言（2024 edition）简体中文版

![Build Status](https://github.com/KaiserY/trpl-zh-cn/workflows/CI/badge.svg)

## 状态

- 本译本对应 Rust 2024 Edition。

PS:

- 对照源码位置：[https://github.com/rust-lang/book/tree/main/src][source]
- 注意源码 `src` 目录一般会比 [https://doc.rust-lang.org/book/](https://doc.rust-lang.org/book/) 要新，如果遇到冲突建议对照 `src` 目录。
- 每章翻译开头都带有官方链接和 commit hash 的注释，若发现与官方不一致，欢迎 Issue 或 PR

[source]: https://github.com/rust-lang/book/tree/main/src

## 校对

部分章节采用 Codex 辅助校对。提示词可参考 [proofreading_prompt.md](proofreading_prompt.md)

## 静态页面构建与文档撰写

### 构建

你可以将本 mdbook 构建成一系列静态 html 页面。这里我们采用 [mdbook](https://rust-lang.github.io/mdBook/index.html) 打包出静态网页。在这之前，你需要安装 [Rust](https://www.rust-lang.org/zh-CN/)。

全局安装 mdbook

```bash
cargo install mdbook
```

cd 到项目目录，然后开始构建。构建好的静态文档会出现在 "./book/html" 中

```bash
mdbook build
```

构建网页版时，mdBook 会通过 Cargo 运行[两个预处理器](packages/mdbook-trpl)。首次构建需要下载 Rust 依赖。它们只处理排版，译文直接写在 `src/*.md` 中。

本地预览时，可以运行以下命令启动 HTTP 服务器。

```bash
mdbook serve
```

### 同步英文原版

保留每章开头的原文链接。校对时从链接中的提交开始查看上游差异，校对完成后再更新链接。示例沿用原版的 `<Listing>`、`number` 和 `file-name`，只翻译 `caption` 的内容。保留示例中的代码、引用路径、锚点和编译选项。例如：

````markdown
<Listing number="1-1" file-name="main.rs" caption="一个打印 `Hello, world!` 的程序">

```rust
fn main() {
    println!("Hello, world!");
}
```

</Listing>
````

示例编号和文件名前缀由各输出格式自动添加。无需手写 `<figure class="listing">`、文件名或示例说明的 HTML。正文插图和表格继续沿用原版的标记。原文中以 `> Note: ` 开头的提示写作 `> 注意：`，带标题的旁注保留 Markdown 引用和标题层级。

### 测试

CI 使用 Rust 1.99.1 和 mdBook 0.5.4。第十七章的示例依赖和原版同步的 [trpl](packages/trpl) 配套库。在仓库根目录运行以下命令可以复现 CI 的示例测试。

```bash
cargo +1.99.1 test --locked --manifest-path packages/mdbook-trpl/Cargo.toml
cargo +1.99.1 test --locked --manifest-path packages/trpl/Cargo.toml
cargo +1.99.1 test --locked --manifest-path epub-builder/Cargo.toml
cargo +1.99.1 build --locked --manifest-path packages/trpl/Cargo.toml
RUSTUP_TOOLCHAIN=1.99.1 mdbook test --library-path packages/trpl/target/debug/deps
```

如果英文原版在相邻的 `../book` 目录中，还可以逐章比对目录顺序、示例编号、文件名和代码引用。测试只读取两个仓库的文件。若英文原版存放在其他目录，请将环境变量 `TRPL_UPSTREAM` 设为其绝对路径。

```bash
cargo test --locked --manifest-path packages/mdbook-trpl/Cargo.toml --test book -- --include-ignored
```

## 社区资源

- Rust 语言中文社区：<https://rustcc.cn/>
- Rust 编程语言社区 1 群，群号：303838735（已满，只能内部邀请）
- Rust 编程语言社区 2 群，群号：813448660

## PDF

[Rust 程序设计语言 简体中文版.pdf](https://kaisery.github.io/trpl-zh-cn/Rust%20%E7%A8%8B%E5%BA%8F%E8%AE%BE%E8%AE%A1%E8%AF%AD%E8%A8%80%20%E7%AE%80%E4%BD%93%E4%B8%AD%E6%96%87%E7%89%88.pdf)

- 由 [mdbook-typst-pdf](https://github.com/KaiserY/mdbook-typst-pdf) 生成，有任何问题欢迎 issue 或 PR
- 本地构建 PDF 需要 `mdbook-typst-pdf` 0.8.0 或更高版本和 [模板](custom-template.typ) 中使用的 Noto 字体。只构建 HTML 时可以跳过 PDF 渲染器。

## EPUB

你可以使用项目中提供的 Rust 构建工具将本书编译为 EPUB 电子书。

在此之前，请确保您的系统已安装了 [Pandoc](https://pandoc.org/)。

在项目根目录下，运行以下命令开始编译：

```bash
cargo run --release --manifest-path epub-builder/Cargo.toml
```

编译成功后，会在根目录下生成 `rust_programming_language.epub`。

## GitBook

本翻译主要采用 [mdBook](https://github.com/rust-lang-nursery/mdBook) 格式。同时支持 [GitBook](https://github.com/GitbookIO/gitbook)，但会缺失部分功能，如一些代码没有语法高亮。

本翻译加速查看站点有：

- 深圳站点：<http://120.78.128.153/rustbook>

[GitBook.com](https://www.gitbook.com/) 地址：<https://kaisery.github.io/trpl-zh-cn/>
