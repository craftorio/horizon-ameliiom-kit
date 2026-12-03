//! The client's words and items by name.
use mod_api::{ClientHost, Identifier, ItemKey};

/// The player's language's line for `key`, else `fallback`.
pub fn tr(host: &dyn ClientHost, key: &str, fallback: &str) -> String {
    host.translate(key).unwrap_or_else(|| fallback.to_owned())
}

/// The item `id` (`minecraft:torch`) as this client knows it, for its icon.
pub fn item_key(host: &dyn ClientHost, id: &str) -> Option<ItemKey> {
    host.item_key(&Identifier::parse(id).ok()?)
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;

    /// The keys of a flat lang file: each line `"key": "text",`.
    fn keys(file: &str) -> BTreeSet<&str> {
        file.lines()
            .filter_map(|line| line.trim().strip_prefix('"'))
            .filter_map(|line| line.split_once("\":"))
            .map(|(key, _)| key)
            .collect()
    }

    #[test]
    fn ru_and_uk_have_every_en_key() {
        let en = keys(include_str!("../assets/kit/lang/en_us.json"));
        assert!(!en.is_empty());
        assert_eq!(en, keys(include_str!("../assets/kit/lang/ru_ru.json")));
        assert_eq!(en, keys(include_str!("../assets/kit/lang/uk_ua.json")));
    }
}
