fn main() -> anyhow::Result<std::process::ExitCode> {
    mdbook_trpl::run(|source| mdbook_trpl::render_listings(source, mdbook_trpl::Output::Html))
}
