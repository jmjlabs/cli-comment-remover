use std::fs;
use std::io::{self, Read};
use std::process::ExitCode;

use clap::{Parser, ValueEnum};
use cli_comment_remover::{CommentStyle, infer_style, strip_comments};

#[derive(Copy, Clone, Debug, ValueEnum)]
enum StyleArg {
    C,
    Hash,
}

#[derive(Parser, Debug)]
#[command(
    name = "cli-comment-remover",
    version,
    about = "Strip comments from source code safely"
)]
struct Cli {
    /// Comment syntax style (auto-detected from file extension if omitted)
    #[arg(short = 's', long = "style", value_enum)]
    style: Option<StyleArg>,

    /// Source file path (reads stdin when omitted)
    file: Option<String>,
}

fn main() -> ExitCode {
    let cli = Cli::parse();

    let (source, style) = match &cli.file {
        Some(path) => match fs::read_to_string(path) {
            Ok(text) => {
                let st = match cli.style {
                    Some(StyleArg::C) => CommentStyle::CStyle,
                    Some(StyleArg::Hash) => CommentStyle::Hash,
                    None => infer_style(path),
                };
                (text, st)
            }
            Err(err) => {
                eprintln!("cli-comment-remover: {path}: {err}");
                return ExitCode::FAILURE;
            }
        },
        None => {
            let mut text = String::new();
            if let Err(err) = io::stdin().read_to_string(&mut text) {
                eprintln!("cli-comment-remover: stdin: {err}");
                return ExitCode::FAILURE;
            }
            let st = match cli.style {
                Some(StyleArg::Hash) => CommentStyle::Hash,
                _ => CommentStyle::CStyle,
            };
            (text, st)
        }
    };

    print!("{}", strip_comments(&source, style));
    ExitCode::SUCCESS
}
