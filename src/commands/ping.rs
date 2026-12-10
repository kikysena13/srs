use serenity::builder::CreateCommand;

pub fn command() -> CreateCommand {
    CreateCommand::new("ping").description("Periksa kesehatan dan latensi bot")
}
