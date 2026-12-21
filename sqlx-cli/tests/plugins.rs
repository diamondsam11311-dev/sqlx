use clap::Parser;

#[test]
fn external_subcommand_is_parsed() {
    let opt = sqlx_cli::Opt::try_parse_from(["sqlx", "example", "--flag", "value"])
        .expect("external subcommand should parse");

    match opt.command {
        sqlx_cli::opt::Command::External(args) => {
            assert_eq!(args, ["example", "--flag", "value"]);
        }
        command => panic!("unexpected command: {command:?}"),
    }
}
