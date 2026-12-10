#[derive(Clone, Debug)]
pub struct GrowthStage {
    pub id: u8,
    pub name: &'static str,
    pub emoji: &'static str,
    pub threshold: u64,
}

pub const STAGES: [GrowthStage; 6] = [
    GrowthStage {
        id: 1,
        name: "Seedling",
        emoji: "🌱",
        threshold: 0,
    },
    GrowthStage {
        id: 2,
        name: "Sprout",
        emoji: "🌿",
        threshold: 100,
    },
    GrowthStage {
        id: 3,
        name: "Young Tree",
        emoji: "🪴",
        threshold: 300,
    },
    GrowthStage {
        id: 4,
        name: "Mature Tree",
        emoji: "🌳",
        threshold: 700,
    },
    GrowthStage {
        id: 5,
        name: "Blooming Tree",
        emoji: "🌸",
        threshold: 1500,
    },
    GrowthStage {
        id: 6,
        name: "Ancient/Legendary Tree",
        emoji: "✨",
        threshold: 3000,
    },
];

pub fn stage_for_points(points: u64) -> &'static GrowthStage {
    STAGES
        .iter()
        .rev()
        .find(|stage| points >= stage.threshold)
        .unwrap_or(&STAGES[0])
}

pub fn progress(points: u64) -> (u64, u64) {
    let stage = stage_for_points(points);
    let stage_index = stage.id as usize - 1;
    if stage_index + 1 >= STAGES.len() {
        return (points.saturating_sub(stage.threshold), u64::MAX);
    }
    let next = STAGES[stage_index + 1].threshold;
    (
        points.saturating_sub(stage.threshold),
        next - stage.threshold,
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn exact_stage_boundaries() {
        assert_eq!(stage_for_points(0).id, 1);
        assert_eq!(stage_for_points(99).id, 1);
        assert_eq!(stage_for_points(100).id, 2);
        assert_eq!(stage_for_points(299).id, 2);
        assert_eq!(stage_for_points(300).id, 3);
        assert_eq!(stage_for_points(3000).id, 6);
    }

    #[test]
    fn progress_does_not_roll_over() {
        assert_eq!(progress(150).0, 50);
        assert_eq!(progress(150).1, 200);
        assert_eq!(progress(300).0, 0);
        assert_eq!(progress(300).1, 400);
    }
}
