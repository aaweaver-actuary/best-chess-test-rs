use super::card_store::CardStore;
use crate::{CardState, EpochDays};
use std::collections::HashMap;

/// Simple in-memory store (non-persistent). Handy for tests and as a cache.
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct MemoryStore {
    map: HashMap<String, CardState>,
}

impl MemoryStore {
    pub fn new() -> Self {
        Self {
            map: HashMap::new(),
        }
    }
}

impl Default for MemoryStore {
    fn default() -> Self {
        Self::new()
    }
}

impl CardStore for MemoryStore {
    fn get(&self, id: &str) -> Option<CardState> {
        self.map.get(id).cloned()
    }
    fn upsert(&mut self, card: CardState) {
        self.map.insert(card.id.clone(), card);
    }
    fn all_due(&self, today_day: EpochDays) -> Vec<CardState> {
        self.map
            .values()
            .filter(|c| !c.suspended && c.due_day <= today_day)
            .cloned()
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::CardState;

    fn make_card(id: &str, due_day: EpochDays, suspended: bool) -> CardState {
        let mut card = CardState::new(id.into(), due_day);
        card.suspended = suspended;
        card
    }

    #[test]
    fn test_new_and_default_are_equivalent() {
        let store1 = MemoryStore::new();
        let store2 = MemoryStore::default();
        assert_eq!(store1.map.len(), 0);
        assert_eq!(store2.map.len(), 0);
    }

    #[test]
    fn test_upsert_and_get() {
        let mut store = MemoryStore::new();
        let card = make_card("a", 10, false);
        store.upsert(card.clone());
        assert_eq!(store.get("a"), Some(card));
        assert_eq!(store.get("missing"), None);
    }

    #[test]
    fn test_upsert_overwrites_existing() {
        let mut store = MemoryStore::new();
        let mut card = make_card("x", 1, false);
        store.upsert(card.clone());
        card.due_day = 99;
        store.upsert(card.clone());
        assert_eq!(store.get("x").unwrap().due_day, 99);
    }

    #[test]
    fn test_all_due_returns_due_and_not_suspended() {
        let mut store = MemoryStore::new();
        let card1 = make_card("a", 5, false);
        let card2 = make_card("b", 10, false);
        let card3 = make_card("c", 15, false);
        let card4 = make_card("d", 10, true); // suspended
        store.upsert(card1.clone());
        store.upsert(card2.clone());
        store.upsert(card3.clone());
        store.upsert(card4.clone());
        let due = store.all_due(10);
        let ids: Vec<_> = due.iter().map(|c| c.id.as_str()).collect();
        assert!(ids.contains(&"a"));
        assert!(ids.contains(&"b"));
        assert!(!ids.contains(&"c"));
        assert!(!ids.contains(&"d"));
    }

    #[test]
    fn test_all_due_empty() {
        let store = MemoryStore::new();
        let due = store.all_due(100);
        assert!(due.is_empty());
    }

    #[test]
    #[should_panic]
    #[allow(clippy::unnecessary_literal_unwrap)]
    fn test_get_missing_card_unwrap_should_panic() {
        let store = MemoryStore::new();
        let _ = store.get("missing").unwrap();
    }

    #[test]
    fn test_get_none_and_result_err() {
        let store = MemoryStore::new();
        assert!(store.get("missing").is_none());
        let res: Result<CardState, &str> = Err("fail");
        assert!(res.is_err());
    }

    #[test]
    #[should_panic]
    fn test_all_due_empty_index_panic() {
        let store = MemoryStore::new();
        let due = store.all_due(100);
        let _ = due[0]; // should panic
    }
}
