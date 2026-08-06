const VERSION: &str = env!("CARGO_PKG_VERSION");

#[derive(Debug, PartialEq, Eq)]
enum Command {
    Help,
    Version,
}

#[derive(Debug, PartialEq, Eq)]
enum CliError {
    UnknownCommand(String),
}

fn parse_args(args: impl IntoIterator<Item = String>) -> Result<Command, CliError> {
    let mut args = args.into_iter();

    match args.next().as_deref() {
        None => Ok(Command::Help),
        Some("-h" | "--help") => Ok(Command::Help),
        Some("-V" | "--version") => Ok(Command::Version),
        Some(other) => Err(CliError::UnknownCommand(other.to_owned())),
    }
}

fn print_help() {
    println!(
        "\
rolla-node {VERSION}

USAGE:
    rolla-node <COMMAND>

OPTIONS:
    -h, --help       Print help
    -V, --version    Print version
"
    );
}

fn print_version() {
    println!("rolla-node {}", VERSION);
}

fn run(args: impl IntoIterator<Item = String>) -> Result<(), CliError> {
    match parse_args(args)? {
        Command::Help => print_help(),
        Command::Version => print_version(),
    }

    Ok(())
}

fn main() {
    if let Err(error) = run(std::env::args().skip(1)) {
        match error {
            CliError::UnknownCommand(command) => {
                eprintln!("unknown command: {command}");
                eprintln!("try: rolla-node --help");
                std::process::exit(2);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn no_args_prints_help() {
        let args = Vec::<String>::new();

        assert_eq!(parse_args(args), Ok(Command::Help));
    }

    #[test]
    fn parser_help_flags() {
        assert_eq!(parse_args(["--help".to_owned()]), Ok(Command::Help));
        assert_eq!(parse_args(["-h".to_owned()]), Ok(Command::Help));
    }

    #[test]
    fn parser_version_flags() {
        assert_eq!(parse_args(["--version".to_owned()]), Ok(Command::Version));
        assert_eq!(parse_args(["-V".to_owned()]), Ok(Command::Version));
    }

    #[test]
    fn rejects_unknown_command() {
        assert_eq!(
            parse_args(["test".to_owned()]),
            Err(CliError::UnknownCommand("test".to_owned()))
        )
    }
}
