use sqlx::{MySql, Pool};

use crate::{database::repositories::Repositories, domain::player::Player, error::AppError};

pub struct PlayerService;

impl PlayerService {
    pub async fn get(
        pool: &Pool<MySql>,
        guild_id: i64,
        user_id: i64,
    ) -> Result<Option<Player>, AppError> {
        Repositories::get_player(pool, guild_id, user_id).await
    }
}
