//! The privacy notice describes what the online services do with personal data,
//! so it is committed with their code instead of being written in the portal.

use chrono::Utc;
use diesel::{ExpressionMethods, OptionalExtension, QueryDsl};
use diesel_async::{AsyncPgConnection, RunQueryDsl};

use crate::models::DocumentKind;
use crate::schema::documents;

/// To update in the same commit as the behaviour it describes.
const PRIVACY_NOTICE: &str = include_str!("../documents/privacy.md");

/// Publish the bundled privacy notice as a new version, if it is not already
/// the current one.
pub async fn publish_privacy_notice(conn: &mut AsyncPgConnection) -> diesel::QueryResult<()> {
    let current: Option<(i32, String)> = documents::table
        .filter(documents::kind.eq(DocumentKind::Privacy))
        .order_by(documents::version.desc())
        .select((documents::version, documents::body))
        .first(conn)
        .await
        .optional()?;
    let version = match current {
        Some((_, body)) if body == PRIVACY_NOTICE => return Ok(()),
        Some((version, _)) => version + 1,
        None => 1,
    };
    diesel::insert_into(documents::table)
        .values((
            documents::kind.eq(DocumentKind::Privacy),
            documents::version.eq(version),
            documents::body.eq(PRIVACY_NOTICE),
            documents::published_at.eq(Utc::now()),
        ))
        .execute(conn)
        .await?;
    tracing::info!("Published version {version} of the privacy notice");
    Ok(())
}
