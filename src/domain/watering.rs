#[derive(Clone, Copy, Debug)]
pub struct GameRules {
    pub watering_cooldown_seconds: i64,
    pub growth_points_per_watering: i64,
    pub coins_per_watering: i64,
}

pub const GAME_RULES: GameRules = GameRules {
    watering_cooldown_seconds: 30,
    growth_points_per_watering: 10,
    coins_per_watering: 5,
};

pub fn remaining_cooldown(
    last: Option<chrono::NaiveDateTime>,
    now: chrono::NaiveDateTime,
    cooldown_seconds: i64,
) -> i64 {
    match last {
        None => 0,
        Some(last) => {
            let elapsed = (now - last).num_seconds();
            (cooldown_seconds - elapsed).max(0)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::TimeZone;

    #[test]
    fn calculates_remaining_cooldown() {
        let now = chrono::Utc
            .with_ymd_and_hms(2026, 1, 1, 12, 0, 30)
            .unwrap()
            .naive_utc();
        let last = chrono::Utc
            .with_ymd_and_hms(2026, 1, 1, 12, 0, 0)
            .unwrap()
            .naive_utc();
        assert_eq!(remaining_cooldown(Some(last), now, 30), 0);
        assert_eq!(remaining_cooldown(Some(last), now, 45), 15);
        assert_eq!(remaining_cooldown(None, now, 30), 0);
    }

    #[test]
    fn no_negative_remaining_time() {
        let now = chrono::Utc
            .with_ymd_and_hms(2026, 1, 1, 12, 1, 0)
            .unwrap()
            .naive_utc();
        let last = chrono::Utc
            .with_ymd_and_hms(2026, 1, 1, 12, 0, 0)
            .unwrap()
            .naive_utc();
        assert_eq!(remaining_cooldown(Some(last), now, 30), 0);
    }
}
