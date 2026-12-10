pub const WATER_BUTTON: &str = "tree_water";
pub const REFRESH_BUTTON: &str = "tree_refresh";

pub fn parse_custom_id(custom_id: &str) -> Option<&'static str> {
    match custom_id {
        WATER_BUTTON => Some(WATER_BUTTON),
        REFRESH_BUTTON => Some(REFRESH_BUTTON),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_known_custom_ids() {
        assert_eq!(parse_custom_id(WATER_BUTTON), Some(WATER_BUTTON));
        assert_eq!(parse_custom_id(REFRESH_BUTTON), Some(REFRESH_BUTTON));
        assert_eq!(parse_custom_id("other"), None);
    }
}
