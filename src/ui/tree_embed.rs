use serenity::builder::{
    CreateButton, CreateEmbed, CreateEmbedFooter, CreateInteractionResponseMessage,
};
use serenity::model::application::ButtonStyle;
use serenity::model::channel::ReactionType;

use crate::database::repositories::GuildTreeRow;
use crate::domain::player::Player;
use crate::domain::tree::{progress, stage_for_points};

pub fn tree_message(
    tree: &GuildTreeRow,
    player: Option<&Player>,
) -> CreateInteractionResponseMessage {
    let stage = stage_for_points(tree.growth_points as u64);
    let (current, needed) = progress(tree.growth_points as u64);
    let filled = if needed == u64::MAX {
        20
    } else {
        ((current as f64 / needed as f64) * 20.0)
            .clamp(0.0, 20.0)
            .round() as usize
    };
    let progress_bar = format!(
        "{}{}",
        "█".repeat(filled),
        "░".repeat(20usize.saturating_sub(filled))
    );

    let mut description = format!(
        "{} **{}**\nLevel **{}** • Stage **{}**",
        stage.emoji, tree.tree_name, stage.id, stage.name
    );
    if needed != u64::MAX {
        description.push_str(&format!("\n`{progress_bar}` {current}/{needed} poin"));
    } else {
        description.push_str(&format!("\n`{progress_bar}` Tahap maksimum"));
    }

    let mut embed = CreateEmbed::new()
        .title("Pohon Bersama Server")
        .description(description)
        .field("Pertumbuhan total", tree.growth_points.to_string(), true)
        .field("Total penyiraman", tree.total_waterings.to_string(), true)
        .footer(CreateEmbedFooter::new(
            "Setiap penyiraman berhasil memberikan +10 poin",
        ));

    if let Some(player) = player {
        embed = embed.field(
            "Kontribusi Anda",
            format!(
                "{} penyiraman • {} poin • {} koin",
                player.total_waterings, player.total_contribution_points, player.coins
            ),
            false,
        );
    }

    let water = CreateButton::new("tree_water")
        .label("Water the tree")
        .emoji(ReactionType::Unicode("💧".to_string()))
        .style(ButtonStyle::Primary);
    let refresh = CreateButton::new("tree_refresh")
        .label("Refresh")
        .emoji(ReactionType::Unicode("🔄".to_string()))
        .style(ButtonStyle::Secondary);

    CreateInteractionResponseMessage::new()
        .embed(embed)
        .button(water)
        .button(refresh)
}
