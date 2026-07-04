use serde::{Deserialize, Serialize};
use std::fmt;
use std::str::FromStr;
use thiserror::Error;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SourceType {
    // Documentation
    Requirement,
    DesignDocument,
    ArchitectureDocument,
    KnowledgeArticle,

    // Ticketing / Workflow
    JiraTicket,
    ServiceNowIncident,
    ChangeRequest,

    // Collaboration
    ConfluencePage,
    SharePointPage,
    Wiki,

    // Version Control
    GitCommit,
    PullRequest,
    ReleaseNote,

    // File Formats
    Pdf,
    Word,
    Markdown,
    Text,
    Email,

    // Internal Knowledge
    SmeAnnotation,
    BusinessRule,
}

impl SourceType {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Requirement => "requirement",
            Self::DesignDocument => "design_document",
            Self::ArchitectureDocument => "architecture_document",
            Self::KnowledgeArticle => "knowledge_article",
            Self::JiraTicket => "jira_ticket",
            Self::ServiceNowIncident => "servicenow_incident",
            Self::ChangeRequest => "change_request",
            Self::ConfluencePage => "confluence_page",
            Self::SharePointPage => "sharepoint_page",
            Self::Wiki => "wiki",
            Self::GitCommit => "git_commit",
            Self::PullRequest => "pull_request",
            Self::ReleaseNote => "release_note",
            Self::Pdf => "pdf",
            Self::Word => "word",
            Self::Markdown => "markdown",
            Self::Text => "text",
            Self::Email => "email",
            Self::SmeAnnotation => "sme_annotation",
            Self::BusinessRule => "business_rule",
        }
    }
}

impl fmt::Display for SourceType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.as_str())
    }
}

#[derive(Debug, Error)]
#[error("Unknown source type: {0}")]
pub struct UnknownSourceTypeError(String);

impl FromStr for SourceType {
    type Err = UnknownSourceTypeError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.to_lowercase().as_str() {
            "requirement" => Ok(Self::Requirement),
            "design_document" | "designdoc" => Ok(Self::DesignDocument),
            "architecture_document" | "archdoc" => Ok(Self::ArchitectureDocument),
            "knowledge_article" | "kb" => Ok(Self::KnowledgeArticle),
            "jira_ticket" | "jira" | "ticket" => Ok(Self::JiraTicket),
            "servicenow_incident" | "incident" | "snow" => Ok(Self::ServiceNowIncident),
            "change_request" | "cr" => Ok(Self::ChangeRequest),
            "confluence_page" | "confluence" => Ok(Self::ConfluencePage),
            "sharepoint_page" | "sharepoint" => Ok(Self::SharePointPage),
            "wiki" => Ok(Self::Wiki),
            "git_commit" | "commit" => Ok(Self::GitCommit),
            "pull_request" | "pr" => Ok(Self::PullRequest),
            "release_note" => Ok(Self::ReleaseNote),
            "pdf" => Ok(Self::Pdf),
            "word" | "docx" | "doc" => Ok(Self::Word),
            "markdown" | "md" => Ok(Self::Markdown),
            "text" | "txt" => Ok(Self::Text),
            "email" | "msg" | "eml" => Ok(Self::Email),
            "sme_annotation" | "annotation" | "sme" => Ok(Self::SmeAnnotation),
            "business_rule" | "rule" => Ok(Self::BusinessRule),
            other => Err(UnknownSourceTypeError(other.to_string())),
        }
    }
}
