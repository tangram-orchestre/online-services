use diesel::prelude::*;
use poem_openapi::Object;

pub use crate::schema::rust_types::InstrumentCategory;

/// An instrument members can play.
#[derive(Object, Queryable, Selectable, Identifiable, AsChangeset)]
#[diesel(table_name = crate::schema::instruments)]
#[diesel(check_for_backend(diesel::pg::Pg))]
pub struct Instrument {
    pub id: i32,
    #[oai(validator(min_length = 1, max_length = 64))]
    pub name: String,
    /// Section of the orchestra.
    pub category: InstrumentCategory,
}

#[derive(Object, Insertable)]
#[diesel(table_name = crate::schema::instruments)]
pub struct NewInstrument {
    #[oai(validator(min_length = 1, max_length = 64))]
    pub name: String,
    /// Section of the orchestra.
    pub category: InstrumentCategory,
}
