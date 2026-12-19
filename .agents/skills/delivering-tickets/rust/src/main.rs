use std::{env, process::ExitCode};

fn main() -> ExitCode {
    match dt::run(env::args().skip(1)) {
        Ok((code, message)) => {
            if !message.is_empty() {
                println!("{message}");
            }
            ExitCode::from(code)
        }
        Err(message) => {
            eprintln!("{message}");
            ExitCode::from(2)
        }
    }
}
