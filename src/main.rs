#![forbid(unsafe_code)]

//! sigmaos-mandoc — render man pages (roff/man/mdoc) to text or HTML.

use std::path::PathBuf;
use std::process::ExitCode;

use clap::{Arg, ArgAction, Command};
use sigmaos_mandoc_lib::{sections, RenderBackend, RenderOpts};

fn main() -> ExitCode {
    let cli = Command::new("sigmaos-mandoc")
        .version(env!("CARGO_PKG_VERSION"))
        .about("Render man pages (roff/man(7)/mdoc(7)) to text or HTML")
        .arg(
            Arg::new("file")
                .help("Man page file (.1, .gz, or roff source)")
                .required_unless_present("stdin"),
        )
        .arg(
            Arg::new("stdin")
                .long("stdin")
                .action(ArgAction::SetTrue)
                .help("Read roff source from stdin"),
        )
        .arg(
            Arg::new("html")
                .long("html")
                .action(ArgAction::SetTrue)
                .help("Render HTML instead of text"),
        )
        .arg(
            Arg::new("width")
                .long("width")
                .value_name("N")
                .default_value("78")
                .help("Output width for text rendering"),
        )
        .arg(
            Arg::new("sections")
                .long("sections")
                .action(ArgAction::SetTrue)
                .help("List section headings only"),
        );

    let m = cli.get_matches();
    let backend = if m.get_flag("html") {
        RenderBackend::Html
    } else {
        RenderBackend::Text
    };
    let opts = RenderOpts {
        backend,
        width: m.get_one::<String>("width").unwrap().parse().unwrap_or(78),
        ..Default::default()
    };

    if m.get_flag("stdin") {
        let mut input = String::new();
        if std::io::Read::read_to_string(&mut std::io::stdin(), &mut input).is_err() {
            eprintln!("sigmaos-mandoc: failed to read stdin");
            return ExitCode::from(2);
        }
        if m.get_flag("sections") {
            for s in sections(&input) {
                println!("{}", s);
            }
            return ExitCode::SUCCESS;
        }
        print!("{}", sigmaos_mandoc_lib::render(&input, &opts));
        return ExitCode::SUCCESS;
    }

    let file = PathBuf::from(m.get_one::<String>("file").unwrap());
    match sigmaos_mandoc_lib::render_file(&file, &opts) {
        Ok(out) => {
            if m.get_flag("sections") {
                // sections mode needs source; re-read for listing
                match std::fs::read(&file)
                    .map_err(|e| e.to_string())
                    .and_then(|b| sigmaos_mandoc_lib::decode_input(&b).map_err(|e| e.to_string()))
                {
                    Ok(src) => {
                        for s in sections(&src) {
                            println!("{}", s);
                        }
                        ExitCode::SUCCESS
                    }
                    Err(e) => {
                        eprintln!("sigmaos-mandoc: {}", e);
                        ExitCode::from(2)
                    }
                }
            } else {
                print!("{}", out);
                ExitCode::SUCCESS
            }
        }
        Err(e) => {
            eprintln!("sigmaos-mandoc: {}", e);
            ExitCode::from(2)
        }
    }
}
