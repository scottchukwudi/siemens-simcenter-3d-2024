//! Minimal command-line interface for the Siemens Simcenter 3D 2024 helper binary.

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
    "Siemens Simcenter 3D 2024 v4.9.3 - Windows helper\n\
     \n\
     USAGE:\n\
         siemens-simcenter-3d-2024-helper <COMMAND>\n\
     \n\
     COMMANDS:\n\
         install    Install or update Siemens Simcenter 3D 2024\n\
         repair     Repair a broken installation\n\
         uninstall  Remove Siemens Simcenter 3D 2024 and its config\n\
         --version  Print version and exit\n\
         --help     Show this help\n"
}
