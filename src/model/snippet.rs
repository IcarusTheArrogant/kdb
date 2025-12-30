use chrono::{DateTime, Utc}; // Changed Local to Utc
use colored::*;
use serde::{Deserialize, Serialize};
use skim::prelude::*;
use std::borrow::Cow;
use uuid::Uuid;

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct Snippet {
    #[serde(default = "Uuid::new_v4")]
    pub id: Uuid,
    pub description: String,
    pub command: String,
    pub tags: Vec<String>,

    // Fixed: ts_seconds requires DateTime<Utc>
    #[serde(with = "chrono::serde::ts_seconds")]
    pub created_at: DateTime<Utc>,
}

impl Snippet {
    pub fn new(description: String, command: String, tags: Vec<String>) -> Self {
        Self {
            id: Uuid::new_v4(),
            description,
            command,
            tags,
            // Fixed: Use Utc::now() instead of Local::now()
            created_at: Utc::now(),
        }
    }

    pub fn display_line(&self) -> String {
        format!(
            "{}  {}  {}",
            self.description.bold().cyan(),
            "|".dimmed(),
            self.command.yellow()
        )
    }

    pub fn search_text(&self) -> String {
        format!(
            "{} {} {}",
            self.description,
            self.command,
            self.tags.join(" ")
        )
    }
}

impl SkimItem for Snippet {
    // FIX: explicit lifetime <'_, str>
    fn text(&self) -> Cow<'_, str> {
        Cow::Owned(self.search_text())
    }

    // FIX: explicit lifetime <'_>
    fn display(&self, _context: DisplayContext) -> AnsiString<'_> {
        AnsiString::parse(&self.display_line())
    }
}
