use serenity::builder::{CreateCommand, CreateCommandOption};
use serenity::model::application::CommandOptionType;

pub fn command() -> CreateCommand {
    CreateCommand::new("profile")
        .description("Lihat profil permainan anggota")
        .add_option(
            CreateCommandOption::new(
                CommandOptionType::User,
                "user",
                "Anggota yang ingin dilihat",
            )
            .required(false),
        )
}
