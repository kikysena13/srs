use serenity::builder::CreateCommand;

pub fn command() -> CreateCommand {
    CreateCommand::new("tree").description("Lihat pohon bersama guild")
}
