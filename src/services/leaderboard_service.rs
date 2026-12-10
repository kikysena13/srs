use sqlx::{MySql, Pool};

use crate::{database::repositories::Repositories, domain::player::Player, error::AppError};

pub struct LeaderboardService;

impl LeaderboardService {
    pub async fn top(
        pool: &Pool<MySql>,
        guild_id: i64,
        metric: &str,
    ) -> Result<Vec<Player>, AppError> {
        Repositories::leaderboard(pool, guild_id, metric, 10).await
    }
}
