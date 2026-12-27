use diesel::{QueryDsl, SelectableHelper};
use diesel_async::RunQueryDsl;
use poem::web::Data;
use poem_openapi::{OpenApi, param::Path, payload::Json};

use crate::auth::policies::{Policy, RequireRole};
use crate::auth::{Principal, Role};
use crate::error::{ApiError, Result};
use crate::{
    AppState,
    models::{self, NewInstrument},
    private::PrivateApiTags,
    schema::instruments,
};

pub struct Api;

#[OpenApi]
impl Api {
    /// Get all instruments
    ///
    /// Open to every member, to choose the ones they play.
    #[oai(path = "/instruments", method = "get", tag = PrivateApiTags::Instruments)]
    pub async fn list_instruments(
        &self,
        Data(state): Data<&AppState>,
    ) -> Result<Json<Vec<models::Instrument>>> {
        let mut conn = state.db_connection_pool.get().await.unwrap();
        Ok(Json(
            instruments::table
                .select(models::Instrument::as_select())
                .load(&mut conn)
                .await?,
        ))
    }

    /// Create an instrument
    #[oai(path = "/instrument", method = "post", tag = PrivateApiTags::Instruments)]
    pub async fn create_instrument(
        &self,
        Data(state): Data<&AppState>,
        Data(principal): Data<&Principal>,
        Json(new_instrument): Json<NewInstrument>,
    ) -> Result<Json<models::Instrument>> {
        RequireRole(Role::Bureau).check(principal)?;
        let mut conn = state.db_connection_pool.get().await.unwrap();
        Ok(Json(
            diesel::insert_into(instruments::table)
                .values(&new_instrument)
                .returning(models::Instrument::as_returning())
                .get_result(&mut conn)
                .await?,
        ))
    }

    /// Update an instrument
    #[oai(path = "/instrument", method = "put", tag = PrivateApiTags::Instruments)]
    pub async fn update_instrument(
        &self,
        Data(state): Data<&AppState>,
        Data(principal): Data<&Principal>,
        Json(instrument): Json<models::Instrument>,
    ) -> Result<()> {
        RequireRole(Role::Bureau).check(principal)?;
        let mut conn = state.db_connection_pool.get().await.unwrap();
        let updated = diesel::update(instruments::table.find(instrument.id))
            .set(&instrument)
            .execute(&mut conn)
            .await?;
        if updated == 0 {
            return Err(ApiError::NotFound);
        }
        Ok(())
    }

    /// Delete an instrument
    #[oai(path = "/instrument/:instrument_id", method = "delete", tag = PrivateApiTags::Instruments)]
    pub async fn delete_instrument(
        &self,
        Data(state): Data<&AppState>,
        Data(principal): Data<&Principal>,
        Path(instrument_id): Path<i32>,
    ) -> Result<()> {
        RequireRole(Role::Bureau).check(principal)?;
        let mut conn = state.db_connection_pool.get().await.unwrap();
        let deleted = diesel::delete(instruments::table.find(instrument_id))
            .execute(&mut conn)
            .await?;
        if deleted == 0 {
            return Err(ApiError::NotFound);
        }
        Ok(())
    }
}
