use sqlx::{MySql, Pool};

use crate::{
    database::repositories::{GuildTreeRow, Repositories},
    error::AppError,
};

pub struct TreeService;

impl TreeService {
    pub async fn get_or_create(
        pool: &Pool<MySql>,
        guild_id: i64,
    ) -> Result<GuildTreeRow, AppError> {
        Repositories::ensure_tree(pool, guild_id).await
    }
}
