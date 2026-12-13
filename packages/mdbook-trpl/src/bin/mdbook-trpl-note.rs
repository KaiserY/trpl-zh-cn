fn main() -> anyhow::Result<std::process::ExitCode> {
    mdbook_trpl::run(|source| Ok(mdbook_trpl::render_notes(source)))
}
