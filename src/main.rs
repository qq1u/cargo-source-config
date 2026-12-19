use std::path::PathBuf;
use std::process::exit;

use toml_edit::{DocumentMut, value};

use source_config::{OFFICIAL, SOURCES};

fn cargo_home() -> Option<PathBuf> {
    if let Some(v) = std::env::var_os("CARGO_HOME") {
        if !v.is_empty() {
            return Some(PathBuf::from(v));
        }
    }

    let home_var = match std::env::consts::OS {
        "windows" => "USERPROFILE",
        _ => "HOME",
    };
    std::env::var_os(home_var)
        .filter(|v| !v.is_empty())
        .map(|v| PathBuf::from(v).join(".cargo"))
}

fn config_path() -> Option<PathBuf> {
    Some(cargo_home()?.join("config.toml"))
}

fn show_sources() {
    println!("Built-in sources (not from config.toml):");
    println!("name=\"{OFFICIAL}\"  (clears replace-with, uses official crates.io)\n");

    for source in SOURCES {
        println!("name=\"{}\"", source.name);
        println!("registry=\"{}\"\n", source.registry);
    }
}

fn show_current() {
    let config_path = config_path().unwrap_or_else(|| {
        eprintln!("cannot find Cargo config path");
        exit(2);
    });

    println!("Config Path {}", config_path.display());
    let content = match std::fs::read_to_string(&config_path) {
        Ok(c) => c,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
            println!("{} doesn't exist", config_path.display());
            return;
        }
        Err(e) => {
            eprintln!("failed to read config: {e}");
            exit(2);
        }
    };
    let doc: DocumentMut = match content.parse() {
        Ok(d) => d,
        Err(e) => {
            eprintln!("parse to DocumentMut failed: {e}");
            exit(2);
        }
    };

    if let Some(table) = doc.get("source").and_then(|s| s.as_table()) {
        for (name, item) in table {
            println!("[source.{name}]");
            println!("{item}");
        }
    }

    let current = doc
        .get("source")
        .and_then(|s| s.get("crates-io"))
        .and_then(|c| c.get("replace-with"))
        .and_then(|v| v.as_str());
    match current {
        Some(name) => {
            let url = doc
                .get("source")
                .and_then(|s| s.get(name))
                .and_then(|t| t.get("registry"))
                .and_then(|v| v.as_str())
                .unwrap_or("(no registry)");
            println!("current: {name} -> {url}");
        }
        None => println!("current: official crates.io (no replace-with)"),
    }
}

fn set_source(name: &str) {
    let Some(path) = config_path() else {
        eprintln!("cannot find Cargo home directory");
        exit(2);
    };

    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).unwrap_or_else(|err| {
            eprintln!("mkdir {} failed: {err}", parent.display());
            exit(2);
        });
    }

    let content = match std::fs::read_to_string(&path) {
        Ok(c) => c,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => String::new(),
        Err(e) => {
            eprintln!("read {} failed: {e}", path.display());
            exit(2);
        }
    };

    let mut doc: DocumentMut = content.parse().unwrap_or_else(|e| {
        eprintln!("parse to DocumentMut failed: {e}");
        exit(2);
    });

    if name == OFFICIAL {
        if let Some(source_table) = doc.get_mut("source").and_then(|s| s.as_table_mut()) {
            let mut crates_io_empty = false;
            if let Some(crates_io) = source_table
                .get_mut("crates-io")
                .and_then(|c| c.as_table_mut())
            {
                crates_io.remove("replace-with");
                crates_io_empty = crates_io.is_empty();
            }
            if crates_io_empty {
                source_table.remove("crates-io");
            }
        }
    } else {
        let Some(source) = SOURCES.iter().find(|r| r.name == name) else {
            eprintln!("unknown source: {name}");
            exit(2);
        };

        doc["source"]["crates-io"]["replace-with"] = value(name);
        doc["source"][name]["registry"] = value(source.registry);
    }

    std::fs::write(&path, doc.to_string()).unwrap_or_else(|err| {
        eprintln!("write to {} failed: {err}", path.display());
        exit(2);
    });

    println!("switched to {name}");
}

fn main() {
    let mut raw: Vec<String> = std::env::args().skip(1).collect();
    if raw.first().map(String::as_str) == Some("source-config") {
        raw.remove(0);
    }

    let mut args = raw.into_iter();
    let command = match args.next() {
        Some(cmd) => cmd,
        None => {
            eprintln!("missing command");
            eprintln!("usage: cargo source-config <show|get|set>");
            eprintln!("  show  list built-in sources (recorded in this tool)");
            eprintln!("  get   show current source from Cargo config.toml");
            eprintln!("  set   switch to a source, e.g. set rsproxy");
            exit(2);
        }
    };

    match command.as_str() {
        "show" => show_sources(),
        "get" | "cur" | "current" => show_current(),
        "set" => {
            let name = match args.next() {
                Some(n) => n,
                None => {
                    eprintln!("missing source name");
                    eprintln!("run `cargo source-config show` to see available sources");
                    std::process::exit(2);
                }
            };

            set_source(&name);
        }
        _ => {
            eprintln!("unknown command: {command}");
            exit(2);
        }
    }
}
