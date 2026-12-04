use clap::Subcommand as _;
use jj_store_model::RepositoryId;

#[test]
fn hosted_history_keeps_jj_global_repository_separate() {
    let repository = "ab".repeat(16);
    let command = crate::commands::Extension::augment_subcommands(jj_cli::commands::default_app());
    let matches = command
        .try_get_matches_from([
            "jj",
            "-R",
            "/working-copy",
            "agent",
            "history",
            "preview",
            "--server",
            "https://store.example",
            "--repo",
            repository.as_str(),
            "--harness",
            "codex",
            "--file",
            "session.jsonl",
        ])
        .unwrap();
    assert_eq!(
        matches.get_one::<String>("repository").unwrap(),
        "/working-copy"
    );
    let preview = matches
        .subcommand_matches("agent")
        .unwrap()
        .subcommand_matches("history")
        .unwrap()
        .subcommand_matches("preview")
        .unwrap();
    assert_eq!(
        preview
            .get_one::<RepositoryId>("hosted-repository")
            .unwrap()
            .to_string(),
        repository
    );
    assert_eq!(
        preview.get_one::<String>("repository").unwrap(),
        "/working-copy"
    );
}
