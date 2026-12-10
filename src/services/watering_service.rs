use sqlx::{MySql, Pool};

use crate::{
    database::repositories::{Repositories, WateringResult},
    error::AppError,
};

pub struct WateringService;

impl WateringService {
    pub async fn water(
        pool: &Pool<MySql>,
        guild_id: i64,
        user_id: i64,
        interaction_id: i64,
    ) -> Result<WateringResult, AppError> {
        Repositories::water(pool, guild_id, user_id, interaction_id).await
    }
}
