//! Generic helpers shared by scanner/protocol orchestration.

/// Case-insensitive contains check for user filters.
pub fn name_matches_filter(name: &str, filter: &str) -> bool {
    if filter.is_empty() {
        return true;
    }
    name.to_lowercase().contains(&filter.to_lowercase())
}

/// Return a stable display name for discovered devices.
pub fn display_name_or_unnamed(name: &str) -> String {
    if name.is_empty() {
        "(unnamed)".to_string()
    } else {
        name.to_string()
    }
}
