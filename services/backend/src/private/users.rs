use diesel::{ExpressionMethods, OptionalExtension, QueryDsl, SelectableHelper};
use diesel_async::{AsyncPgConnection, RunQueryDsl};
use poem::web::Data;
use poem_openapi::{Object, OpenApi, payload::Json};

use crate::AppState;
use crate::auth::{AuthentikUser, Principal};
use crate::error::Result;
use crate::models::{AuthentikAccount, User};
use crate::private::PrivateApiTags;
use crate::schema::users;

pub struct Api;

/// The logged in user.
#[derive(Object)]
struct CurrentUser {
    id: i32,
    username: String,
    email: String,
    /// Authentik groups, which give the roles.
    groups: Vec<String>,
}

#[OpenApi]
impl Api {
    /// Get the current logged in user.
    #[oai(path = "/users/me", method = "get", tag = PrivateApiTags::User)]
    async fn users_me(
        &self,
        state: Data<&AppState>,
        Data(principal): Data<&Principal>,
    ) -> Result<Json<CurrentUser>> {
        let mut conn = state.db_connection_pool.get().await.unwrap();
        let user = up_to_date_user(&mut conn, &principal.user).await?;
        Ok(Json(CurrentUser {
            id: user.id,
            username: user.username,
            email: user.email,
            // From the request, like the permission checks.
            groups: principal.user.groups.clone(),
        }))
    }
}

/// Get the row of an account, created on its first visit and updated when its
/// username or email changed in Authentik.
async fn up_to_date_user(
    conn: &mut AsyncPgConnection,
    account: &AuthentikUser,
) -> diesel::QueryResult<User> {
    let user = users::table
        .filter(users::authentik_id.eq(account.id))
        .select(User::as_select())
        .first(conn)
        .await
        .optional()?;
    if let Some(user) = user
        && user.username == account.username
        && user.email == account.email
    {
        return Ok(user);
    }

    let account = AuthentikAccount {
        authentik_id: account.id,
        username: &account.username,
        email: &account.email,
    };
    // An upsert, as the first page load may send several requests at once.
    diesel::insert_into(users::table)
        .values(&account)
        .on_conflict(users::authentik_id)
        .do_update()
        .set(&account)
        .returning(User::as_returning())
        .get_result(conn)
        .await
}
