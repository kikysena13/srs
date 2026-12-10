use serenity::builder::CreateCommand;

pub fn command() -> CreateCommand {
    CreateCommand::new("help").description("Tampilkan panduan perintah bot")
}
