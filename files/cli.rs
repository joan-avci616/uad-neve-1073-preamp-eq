//! Minimal command-line interface for the Uad Neve 1073 Preamp Eq helper binary.

use std::env;

pub enum Command {
    Version,
    Help,
    Install,
    Repair,
    Uninstall,
    Unknown(String),
}

pub fn parse() -> Command {
    let args: Vec<String> = env::args().skip(1).collect();
    match args.first().map(|s| s.as_str()).unwrap_or("") {
        "--version" | "-v" => Command::Version,
        "--help"    | "-h" => Command::Help,
        "install"          => Command::Install,
        "repair"           => Command::Repair,
        "uninstall"        => Command::Uninstall,
        other              => Command::Unknown(other.to_string()),
    }
}

pub fn help_text() -> &'static str {
    "Uad Neve 1073 Preamp Eq v2.0.12 - Windows helper\n\
     \n\
     USAGE:\n\
         uad-neve-1073-preamp-eq-helper <COMMAND>\n\
     \n\
     COMMANDS:\n\
         install    Install or update Uad Neve 1073 Preamp Eq\n\
         repair     Repair a broken installation\n\
         uninstall  Remove Uad Neve 1073 Preamp Eq and its config\n\
         --version  Print version and exit\n\
         --help     Show this help\n"
}
