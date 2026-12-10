use serenity::builder::{CreateCommand, CreateCommandOption};
use serenity::model::application::CommandOptionType;

pub fn command() -> CreateCommand {
    CreateCommand::new("leaderboard")
        .description("Lihat 10 pemain teratas")
        .add_option(
            CreateCommandOption::new(CommandOptionType::String, "metric", "Metrik peringkat")
                .required(false)
                .add_string_choice("Waterings", "waterings")
                .add_string_choice("Contribution points", "contribution")
                .add_string_choice("Coins", "coins"),
        )
}
