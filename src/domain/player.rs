#[derive(Clone, Debug, sqlx::FromRow)]
pub struct Player {
    pub discord_user_id: i64,
    pub coins: i64,
    pub total_waterings: i64,
    pub total_contribution_points: i64,
    pub last_watering_at: Option<chrono::NaiveDateTime>,
}
