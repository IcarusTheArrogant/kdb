use crate::model::Snippet;
use anyhow::{Context, Result};
use colored::*;
use directories::ProjectDirs;
use inquire::Confirm;
use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::PathBuf;
use uuid::Uuid;

const APP_QUALIFIER: &str = "com";
const APP_ORGANIZATION: &str = "kdb";
const APP_NAME: &str = "kdb";
const SNIPPETS_FILE: &str = "snippets.json";
const BACKUP_SUFFIX: &str = ".backup";

pub struct Store {
    path: PathBuf,
    pub dir: PathBuf,
    snippets: Vec<Snippet>, // Private for safety
}

impl Store {
    pub fn load() -> Result<Self> {
        let dirs = ProjectDirs::from(APP_QUALIFIER, APP_ORGANIZATION, APP_NAME)
            .context("Could not determine project directories")?;

        let data_dir = dirs.data_dir();
        fs::create_dir_all(data_dir).context("Failed to create data directory")?;

        let path = data_dir.join(SNIPPETS_FILE);

        let snippets = if path.exists() {
            Self::load_with_backup(&path)?
        } else {
            Vec::new()
        };

        Ok(Self {
            path,
            dir: data_dir.to_path_buf(),
            snippets,
        })
    }

    fn load_with_backup(path: &PathBuf) -> Result<Vec<Snippet>> {
        let content = fs::read_to_string(path).context("Failed to read snippets file")?;

        match serde_json::from_str(&content) {
            Ok(snippets) => Ok(snippets),
            Err(e) => {
                eprintln!(
                    "{}",
                    "Warning: Corrupted snippets file detected!".red().bold()
                );
                let backup_path = path.with_extension(format!("json{}", BACKUP_SUFFIX));
                fs::copy(path, &backup_path)
                    .context("Failed to create backup of corrupted file")?;
                eprintln!("Backup created at: {}", backup_path.display());
                eprintln!("Parse error: {}", e);

                let start_fresh = Confirm::new("Start with empty database?")
                    .with_default(false)
                    .prompt()
                    .unwrap_or(false);

                if start_fresh {
                    Ok(Vec::new())
                } else {
                    Err(anyhow::anyhow!(
                        "Cannot load corrupted snippets. Please fix {} or delete it.",
                        path.display()
                    ))
                }
            }
        }
    }

    pub fn snippets(&self) -> &[Snippet] {
        &self.snippets
    }

    pub fn snippets_sorted(&self) -> Vec<&Snippet> {
        let mut sorted: Vec<&Snippet> = self.snippets.iter().collect();
        sorted.sort_by(|a, b| {
            a.description
                .to_lowercase()
                .cmp(&b.description.to_lowercase())
        });
        sorted
    }

    fn save(&self) -> Result<()> {
        let temp_path = self.path.with_extension("json.tmp");
        let mut file = OpenOptions::new()
            .write(true)
            .create(true)
            .truncate(true)
            .open(&temp_path)
            .context("Failed to open temporary file for writing")?;

        let json =
            serde_json::to_string_pretty(&self.snippets).context("Failed to serialize snippets")?;
        file.write_all(json.as_bytes())
            .context("Failed to write to temporary file")?;
        file.sync_all()
            .context("Failed to sync temporary file to disk")?;
        fs::rename(&temp_path, &self.path)
            .context("Failed to move temporary file to final location")?;
        Ok(())
    }

    pub fn add(&mut self, mut snippet: Snippet) -> Result<()> {
        // Normalize tags
        snippet.tags = snippet
            .tags
            .into_iter()
            .map(|t| t.to_lowercase().trim().to_string())
            .filter(|t| !t.is_empty())
            .collect();
        self.snippets.push(snippet);
        self.save()
    }

    pub fn update(&mut self, id: Uuid, mut snippet: Snippet) -> Result<()> {
        snippet.tags = snippet
            .tags
            .into_iter()
            .map(|t| t.to_lowercase().trim().to_string())
            .filter(|t| !t.is_empty())
            .collect();

        let pos = self
            .snippets
            .iter()
            .position(|s| s.id == id)
            .context("Snippet not found")?;
        snippet.id = id; // Force ID preservation
        self.snippets[pos] = snippet;
        self.save()
    }

    pub fn remove_by_id(&mut self, id: Uuid) -> Result<()> {
        let pos = self
            .snippets
            .iter()
            .position(|s| s.id == id)
            .context("Snippet not found")?;
        self.snippets.remove(pos);
        self.save()
    }

    pub fn find_by_id(&self, id: Uuid) -> Option<&Snippet> {
        self.snippets.iter().find(|s| s.id == id)
    }

    pub fn select_and_get(
        &self,
        selector: impl FnOnce(&[Snippet]) -> Result<Uuid>,
    ) -> Result<&Snippet> {
        let id = selector(&self.snippets)?;
        self.find_by_id(id)
            .context("Snippet not found after selection")
    }
}
