const VERSION: &str = env!("CARGO_PKG_VERSION");

#[derive(Debug, PartialEq, Eq)]
enum Command {
    Help,
    Version,
    Listen,
    Dial(String),
}

#[derive(Debug, PartialEq, Eq)]
pub enum CliError {
    UnknownCommand(String),
    MissingArgument(&'static str),
    UnexpectedArgument(String),
}

fn parse_args(args: impl IntoIterator<Item = String>) -> Result<Command, CliError> {
    let mut args = args.into_iter();

    match args.next().as_deref() {
        None => Ok(Command::Help),
        Some("-h" | "--help") => match args.next() {
            Some(arg) => Err(CliError::UnexpectedArgument(arg)),
            None => Ok(Command::Help),
        },

        Some("-V" | "--version") => match args.next() {
            Some(arg) => Err(CliError::UnexpectedArgument(arg)),
            None => Ok(Command::Version),
        },

        Some("listen") => match args.next() {
            Some(arg) => Err(CliError::UnexpectedArgument(arg)),
            None => Ok(Command::Listen),
        },
        Some("dial") => {
            let address = args.next().ok_or(CliError::MissingArgument("address"))?;

            match args.next() {
                Some(extra) => Err(CliError::UnexpectedArgument(extra)),
                None => Ok(Command::Dial(address)),
            }
        }
        Some(other) => Err(CliError::UnknownCommand(other.to_owned())),
    }
}

fn print_help() {
    println!(
        "\
rolla-node {VERSION}

USAGE:
    rolla-node [OPTIONS]
    rolla-node listen
    rolla-node dial <address>

COMMANDS:
    listen          Listening
    dial <address>  Dialing with address

OPTIONS:
    -h, --help            Print help
    -V, --version         Print version
"
    );
}

fn print_version() {
    println!("rolla-node {}", VERSION);
}

fn listen() {
    println!("listening not implemented yet");
}

fn dial(address: String) {
    println!("dialing {address} is not implemented yet");
}

pub fn run(args: impl IntoIterator<Item = String>) -> Result<(), CliError> {
    match parse_args(args)? {
        Command::Help => print_help(),
        Command::Version => print_version(),
        Command::Listen => listen(),
        Command::Dial(address) => dial(address),
    }

    Ok(())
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
    fn parser_listen_flags() {
        assert_eq!(parse_args(["listen".to_owned()]), Ok(Command::Listen));
    }

    #[test]
    fn parser_dial_flags() {
        assert_eq!(
            parse_args(["dial".to_owned(), "127.0.0.1:9000".to_owned()]),
            Ok(Command::Dial("127.0.0.1:9000".to_owned()))
        );

        assert_eq!(
            parse_args(["dial".to_owned()]),
            Err(CliError::MissingArgument("address"))
        );
    }

    #[test]
    fn rejects_unknown_command() {
        assert_eq!(
            parse_args(["test".to_owned()]),
            Err(CliError::UnknownCommand("test".to_owned()))
        )
    }

    #[test]
    fn reject_unexpected_argument() {
        assert_eq!(
            parse_args(["--help".to_owned(), "unexpected_arg".to_owned()]),
            Err(CliError::UnexpectedArgument("unexpected_arg".to_owned()))
        );
        assert_eq!(
            parse_args(["-h".to_owned(), "unexpected_arg".to_owned()]),
            Err(CliError::UnexpectedArgument("unexpected_arg".to_owned()))
        );

        assert_eq!(
            parse_args(["--version".to_owned(), "unexpected_arg".to_owned()]),
            Err(CliError::UnexpectedArgument("unexpected_arg".to_owned()))
        );
        assert_eq!(
            parse_args(["-V".to_owned(), "unexpected_arg".to_owned()]),
            Err(CliError::UnexpectedArgument("unexpected_arg".to_owned()))
        );

        assert_eq!(
            parse_args(["listen".to_owned(), "unexpected_arg".to_owned()]),
            Err(CliError::UnexpectedArgument("unexpected_arg".to_owned()))
        );

        assert_eq!(
            parse_args([
                "dial".to_owned(),
                "127.0.0.1:9000".to_owned(),
                "unexpected_arg".to_owned()
            ]),
            Err(CliError::UnexpectedArgument("unexpected_arg".to_owned()))
        );
    }
}
