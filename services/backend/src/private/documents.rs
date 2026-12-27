use chrono::Utc;
use diesel::{ExpressionMethods, OptionalExtension, QueryDsl, SelectableHelper, dsl::max};
use diesel_async::{AsyncConnection, RunQueryDsl};
use poem::web::Data;
use poem_openapi::{OpenApi, param::Path, payload::Json};

use crate::auth::policies::{Policy, RequireRole};
use crate::auth::{Principal, Role};
use crate::error::{ApiError, Result};
use crate::{
    AppState,
    models::{self, DocumentContent, DocumentHistory, DocumentKind, NewDocument},
    private::PrivateApiTags,
    schema::documents,
};

fn check_can_write(principal: &Principal, kind: DocumentKind) -> Result<()> {
    RequireRole(Role::Bureau).check(principal)?;
    if !kind.is_editable() {
        return Err(ApiError::Forbidden);
    }
    Ok(())
}

pub struct Api;

#[OpenApi]
impl Api {
    /// Get the documents with all their versions
    ///
    /// Open to every member. Only Bureau gets the drafts.
    #[oai(path = "/documents", method = "get", tag = PrivateApiTags::Documents)]
    pub async fn list_documents(
        &self,
        Data(state): Data<&AppState>,
        Data(principal): Data<&Principal>,
    ) -> Result<Json<Vec<DocumentHistory>>> {
        let mut query = documents::table
            .select(models::Document::as_select())
            .order_by(documents::version.desc())
            .into_boxed();
        if !principal.has_role(Role::Bureau) {
            query = query.filter(documents::published_at.is_not_null());
        }
        let mut conn = state.db_connection_pool.get().await.unwrap();
        let mut versions: Vec<models::Document> = query.load(&mut conn).await?;
        Ok(Json(
            DocumentKind::ALL
                .into_iter()
                .map(|kind| DocumentHistory {
                    kind,
                    editable: kind.is_editable(),
                    versions: versions.extract_if(.., |d| d.kind == kind).collect(),
                })
                .collect(),
        ))
    }

    /// Save the draft of a document
    ///
    /// Creates the next version if there is no draft yet.
    #[oai(path = "/documents/:kind/draft", method = "put", tag = PrivateApiTags::Documents)]
    pub async fn save_document_draft(
        &self,
        Data(state): Data<&AppState>,
        Data(principal): Data<&Principal>,
        Path(kind): Path<DocumentKind>,
        Json(content): Json<DocumentContent>,
    ) -> Result<Json<models::Document>> {
        check_can_write(principal, kind)?;
        let mut conn = state.db_connection_pool.get().await.unwrap();
        let draft = conn
            .transaction::<_, ApiError, _>(async move |conn| {
                let updated = diesel::update(documents::table)
                    .filter(documents::kind.eq(kind))
                    .filter(documents::published_at.is_null())
                    .set(&content)
                    .returning(models::Document::as_returning())
                    .get_result(conn)
                    .await
                    .optional()?;
                if let Some(draft) = updated {
                    return Ok(draft);
                }

                let last_version: Option<i32> = documents::table
                    .filter(documents::kind.eq(kind))
                    .select(max(documents::version))
                    .first(conn)
                    .await?;
                Ok(diesel::insert_into(documents::table)
                    .values(NewDocument {
                        kind,
                        version: last_version.unwrap_or(0) + 1,
                        content,
                    })
                    .returning(models::Document::as_returning())
                    .get_result(conn)
                    .await?)
            })
            .await?;
        Ok(Json(draft))
    }

    /// Delete the draft of a document
    #[oai(path = "/documents/:kind/draft", method = "delete", tag = PrivateApiTags::Documents)]
    pub async fn delete_document_draft(
        &self,
        Data(state): Data<&AppState>,
        Data(principal): Data<&Principal>,
        Path(kind): Path<DocumentKind>,
    ) -> Result<()> {
        check_can_write(principal, kind)?;
        let mut conn = state.db_connection_pool.get().await.unwrap();
        let deleted = diesel::delete(documents::table)
            .filter(documents::kind.eq(kind))
            .filter(documents::published_at.is_null())
            .execute(&mut conn)
            .await?;
        if deleted == 0 {
            return Err(ApiError::NotFound);
        }
        Ok(())
    }

    /// Publish the draft of a document
    ///
    /// It becomes the current version, and can no longer be changed.
    #[oai(path = "/documents/:kind/draft/publish", method = "post", tag = PrivateApiTags::Documents)]
    pub async fn publish_document_draft(
        &self,
        Data(state): Data<&AppState>,
        Data(principal): Data<&Principal>,
        Path(kind): Path<DocumentKind>,
    ) -> Result<Json<models::Document>> {
        check_can_write(principal, kind)?;
        let mut conn = state.db_connection_pool.get().await.unwrap();
        diesel::update(documents::table)
            .filter(documents::kind.eq(kind))
            .filter(documents::published_at.is_null())
            .set(documents::published_at.eq(Utc::now()))
            .returning(models::Document::as_returning())
            .get_result(&mut conn)
            .await
            .optional()?
            .map(Json)
            .ok_or(ApiError::NotFound)
    }
}
