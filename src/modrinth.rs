use anyhow::{Context, Result};
use reqwest::Client;
use serde::Deserialize;

const API_BASE: &str = "https://api.modrinth.com/v2";

#[derive(Debug, Deserialize)]
struct FileHashes {
    sha512: String,
}

#[derive(Debug, Deserialize)]
pub struct ProjectFile {
    filename: String,
    url: String,
    hashes: FileHashes,
    #[serde(default)]
    primary: bool,
}

#[derive(Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
enum VersionType {
    Release,
    Beta,
    Alpha,
}

#[derive(Debug, Deserialize)]
struct ProjectVersion {
    files: Vec<ProjectFile>,
    version_type: VersionType,
}

pub fn client() -> Result<Client> {
    Client::builder()
        .user_agent(concat!(
            env!("CARGO_PKG_NAME"),
            "/",
            env!("CARGO_PKG_VERSION"),
            " (",
            env!("CARGO_PKG_REPOSITORY"),
            ")"
        ))
        .build()
        .context("Failed to build HTTP client")
}

pub async fn fetch_project_file(
    client: &Client,
    project: &str,
    loader: &str,
    game_version: &str,
    all_versions: bool,
) -> Result<ProjectFile> {
    let versions: Vec<ProjectVersion> = client
        .get(format!("{API_BASE}/project/{project}/version"))
        .query(&[
            ("loaders", format!(r#"["{loader}"]"#)),
            ("game_versions", format!(r#"["{game_version}"]"#)),
        ])
        .send()
        .await
        .context("Failed to fetch from Modrinth API")?
        .error_for_status()?
        .json()
        .await
        .context("Failed to parse response from Modrinth API")?;

    let mut files = versions
        .into_iter()
        .find(|version| all_versions || version.version_type == VersionType::Release)
        .context("No matching versions found")?
        .files;

    match files.iter().position(|file| file.primary) {
        Some(index) => Ok(files.swap_remove(index)),
        None => files.into_iter().next().context("No version file found"),
    }
}

pub fn nix_entry(file: &ProjectFile) -> String {
    format!(
        r#"  "plugins/{}" = pkgs.fetchurl {{ url = "{}"; sha512 = "{}"; }};"#,
        file.filename, file.url, file.hashes.sha512
    )
}
