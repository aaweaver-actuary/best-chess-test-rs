use crate::{CardState, EpochDays};

/// Abstraction over persistence layer for card states.
pub trait CardStore {
    fn get(&self, id: &str) -> Option<CardState>;
    fn upsert(&mut self, card: CardState);
    fn all_due(&self, today_day: EpochDays) -> Vec<CardState>;
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::CardState;
    use std::collections::HashMap;

    struct MockStorer {
        map: HashMap<String, CardState>,
    }

    impl MockStorer {
        fn new() -> Self {
            Self {
                map: HashMap::new(),
            }
        }
    }

    impl CardStore for MockStorer {
        fn get(&self, id: &str) -> Option<CardState> {
            self.map.get(id).cloned()
        }
        fn upsert(&mut self, card: CardState) {
            self.map.insert(card.id.clone(), card);
        }
        fn all_due(&self, today_day: EpochDays) -> Vec<CardState> {
            self.map
                .values()
                .filter(|c| c.due_day <= today_day)
                .cloned()
                .collect()
        }
    }

    fn make_card(id: &str, due_day: EpochDays) -> CardState {
        CardState::new(id.into(), due_day)
    }

    #[test]
    fn test_upsert_and_get() {
        let mut store = MockStorer::new();
        let card = make_card("a", 10);
        store.upsert(card.clone());
        assert_eq!(store.get("a"), Some(card));
        assert_eq!(store.get("missing"), None);
    }

    #[test]
    fn test_all_due_returns_due_cards() {
        let mut store = MockStorer::new();
        let card1 = make_card("a", 5);
        let card2 = make_card("b", 10);
        let card3 = make_card("c", 15);
        store.upsert(card1.clone());
        store.upsert(card2.clone());
        store.upsert(card3.clone());
        let due = store.all_due(10);
        let ids: Vec<_> = due.iter().map(|c| c.id.as_str()).collect();
        assert!(ids.contains(&"a"));
        assert!(ids.contains(&"b"));
        assert!(!ids.contains(&"c"));
    }

    #[test]
    fn test_upsert_overwrites_existing() {
        let mut store = MockStorer::new();
        let mut card = make_card("x", 1);
        store.upsert(card.clone());
        card.due_day = 99;
        store.upsert(card.clone());
        assert_eq!(store.get("x").unwrap().due_day, 99);
    }

    #[test]
    fn test_all_due_empty() {
        let store = MockStorer::new();
        let due = store.all_due(100);
        assert!(due.is_empty());
    }

    #[test]
    #[should_panic]
    #[allow(clippy::unnecessary_literal_unwrap)]
    fn test_get_missing_card_unwrap_should_panic() {
        let store = MockStorer::new();
        let _ = store.get("missing").unwrap();
    }

    #[test]
    fn test_get_none_and_result_err() {
        let store = MockStorer::new();
        assert!(store.get("missing").is_none());
        let res: Result<CardState, &str> = Err("fail");
        assert!(res.is_err());
    }

    #[test]
    #[should_panic]
    fn test_all_due_empty_index_panic() {
        let store = MockStorer::new();
        let due = store.all_due(100);
        let _ = due[0]; // should panic
    }
}
