mod cli;
mod tcp;
mod transport;

fn main() {
    if let Err(error) = cli::run(std::env::args().skip(1)) {
        match error {
            cli::CliError::UnknownCommand(command) => {
                eprintln!("unknown command: {command}");
                eprintln!("try: rolla-node --help");
                std::process::exit(2);
            }

            cli::CliError::MissingArgument(address) => {
                eprintln!("missing argument: {address}");
                eprintln!("try: rolla-node --help");
                std::process::exit(2);
            }

            cli::CliError::UnexpectedArgument(arg) => {
                eprintln!("unexpected argument: {arg}");
                eprintln!("try: rolla-node --help");
                std::process::exit(2);
            }
        }
    }
}
