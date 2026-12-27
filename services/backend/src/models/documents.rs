use chrono::{DateTime, Utc};
use diesel::prelude::*;
use poem_openapi::Object;

pub use crate::schema::rust_types::DocumentKind;

impl DocumentKind {
    pub const ALL: [Self; 3] = [Self::Privacy, Self::Charter, Self::Photo];

    /// Whether Bureau writes it in the portal. The privacy notice describes
    /// what the online services do, so it is committed with their code.
    pub fn is_editable(self) -> bool {
        match self {
            Self::Privacy => false,
            Self::Charter | Self::Photo => true,
        }
    }
}

/// A kind of document, with all its versions.
#[derive(Object)]
pub struct DocumentHistory {
    pub kind: DocumentKind,
    /// Whether Bureau can write new versions.
    pub editable: bool,
    /// Most recent first: the draft, if any, then the current version.
    pub versions: Vec<Document>,
}

/// A version of a text members read and answer.
#[derive(Object, Queryable, Selectable, Identifiable)]
#[diesel(table_name = crate::schema::documents)]
#[diesel(check_for_backend(diesel::pg::Pg))]
pub struct Document {
    pub id: i32,
    pub kind: DocumentKind,
    /// Starts at 1 for each kind.
    pub version: i32,
    /// Markdown.
    pub body: String,
    /// Absent for a draft.
    pub published_at: Option<DateTime<Utc>>,
}

#[derive(Insertable)]
#[diesel(table_name = crate::schema::documents)]
pub struct NewDocument {
    pub kind: DocumentKind,
    pub version: i32,
    #[diesel(embed)]
    pub content: DocumentContent,
}

/// What Bureau writes.
#[derive(Object, Insertable, AsChangeset)]
#[diesel(table_name = crate::schema::documents)]
pub struct DocumentContent {
    /// Markdown.
    #[oai(validator(min_length = 1))]
    pub body: String,
}
