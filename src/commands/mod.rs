use serenity::builder::CreateCommand;

pub mod help;
pub mod leaderboard;
pub mod ping;
pub mod profile;
pub mod tree;

pub fn commands() -> Vec<CreateCommand> {
    vec![
        tree::command(),
        profile::command(),
        leaderboard::command(),
        help::command(),
        ping::command(),
    ]
}
