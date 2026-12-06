use std::{
    env, fs,
    io::{self, Write},
    path::PathBuf,
};

use anyhow::{Context, Result};
use clap::{CommandFactory, Parser, Subcommand};
use clap_complete::Shell;
use futures_util::future::try_join_all;

mod modrinth;

/// Basic program that generates list of plugin versions that can be used with nix-minecraft
#[derive(Parser, Debug)]
#[command(author, version, about, args_conflicts_with_subcommands = true)]
struct Cli {
    #[command(subcommand)]
    command: Option<Command>,

    #[command(flatten)]
    generate: Option<GenerateArgs>,
}

#[derive(Subcommand, Debug)]
enum Command {
    /// Print shell completions to stdout
    Completions { shell: Shell },
}

#[derive(clap::Args, Debug)]
struct GenerateArgs {
    /// Loader type, examples: paper, fabric, bukkit
    #[arg(short, long, default_value = "paper")]
    loader: String,

    /// Game version, example: 1.21.1
    #[arg(short, long)]
    game_version: String,

    /// Project IDs, either id or slug from the website
    #[arg(short, long, required = true)]
    project: Vec<String>,

    /// Include all versions, by default only release versions are fetched
    #[arg(long)]
    all_versions: bool,

    /// File to write output to
    #[arg(short, long)]
    file: Option<PathBuf>,
}

#[tokio::main]
async fn main() -> Result<()> {
    let cli = Cli::parse();
    match (cli.command, cli.generate) {
        (Some(Command::Completions { shell }), _) => {
            let mut cmd = Cli::command();
            let name = cmd.get_name().to_owned();
            clap_complete::generate(shell, &mut cmd, name, &mut io::stdout());
            Ok(())
        }
        (None, Some(args)) => generate(args).await,
        (None, None) => Ok(Cli::command().print_help()?),
    }
}

async fn generate(args: GenerateArgs) -> Result<()> {
    let client = modrinth::client()?;

    let files = try_join_all(args.project.iter().map(|project| {
        let (client, args) = (&client, &args);
        async move {
            modrinth::fetch_project_file(
                client,
                project,
                &args.loader,
                &args.game_version,
                args.all_versions,
            )
            .await
            .with_context(|| format!("Failed to fetch project file for {project:?}"))
        }
    }))
    .await?;

    let cli_args = env::args().skip(1).collect::<Vec<_>>().join(" ");
    let plugin_lines = files
        .iter()
        .map(modrinth::nix_entry)
        .collect::<Vec<_>>()
        .join("\n");
    let output = format!(
        "# auto generated with nix-minecraft-plugin-upgrade {cli_args}\n\
         {{ pkgs, ... }}: {{\n\
         {plugin_lines}\n\
         }}\n"
    );

    match args.file {
        Some(path) => fs::write(&path, output)
            .with_context(|| format!("Failed to write {}", path.display()))?,
        None => io::stdout()
            .write_all(output.as_bytes())
            .context("Failed to write to stdout")?,
    }

    Ok(())
}
