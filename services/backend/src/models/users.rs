use diesel::prelude::*;

/// An Authentik account.
#[derive(Queryable, Selectable, Identifiable)]
#[diesel(table_name = crate::schema::users)]
#[diesel(check_for_backend(diesel::pg::Pg))]
pub struct User {
    pub id: i32,
    pub username: String,
    pub email: String,
}

/// What Authentik knows about an account.
#[derive(Insertable, AsChangeset)]
#[diesel(table_name = crate::schema::users)]
pub struct AuthentikAccount<'a> {
    pub authentik_id: i32,
    pub username: &'a str,
    pub email: &'a str,
}
