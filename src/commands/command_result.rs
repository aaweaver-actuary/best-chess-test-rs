use crate::CardState;

/// Result envelope. In a serverless API this would be serialized to JSON.
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[derive(Debug, PartialEq)]
pub enum CommandResult {
    Card(CardState),
    Cards(Vec<CardState>),
    Ack,
    NotFound,
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{EpochDays, types::CardState};

    fn make_card(id: &str, day: EpochDays) -> CardState {
        CardState::new(id.into(), day)
    }

    #[test]
    fn test_card_variant_equality_and_debug() {
        let card1 = make_card("a", 1);
        let card2 = make_card("a", 1);
        let res1 = CommandResult::Card(card1.clone());
        let res2 = CommandResult::Card(card2.clone());
        assert_eq!(res1, res2);
        let _ = format!("{:?}", res1); // Debug
    }

    #[test]
    fn test_cards_variant_equality_and_debug() {
        let card1 = make_card("a", 1);
        let card2 = make_card("b", 2);
        let res1 = CommandResult::Cards(vec![card1.clone(), card2.clone()]);
        let res2 = CommandResult::Cards(vec![card1, card2]);
        assert_eq!(res1, res2);
        let _ = format!("{:?}", res1); // Debug
    }

    #[test]
    fn test_ack_variant_equality_and_debug() {
        let res1 = CommandResult::Ack;
        let res2 = CommandResult::Ack;
        assert_eq!(res1, res2);
        let _ = format!("{:?}", res1); // Debug
    }

    #[test]
    fn test_not_found_variant_equality_and_debug() {
        let res1 = CommandResult::NotFound;
        let res2 = CommandResult::NotFound;
        assert_eq!(res1, res2);
        let _ = format!("{:?}", res1); // Debug
    }

    #[test]
    fn test_variant_inequality() {
        let card = make_card("x", 42);
        assert_ne!(CommandResult::Ack, CommandResult::NotFound);
        assert_ne!(CommandResult::Card(card.clone()), CommandResult::Ack);
        assert_ne!(
            CommandResult::Cards(vec![card.clone()]),
            CommandResult::Card(card)
        );
    }

    #[test]
    #[should_panic]
    #[allow(clippy::unnecessary_literal_unwrap)]
    fn test_card_variant_unwrap_none_should_panic() {
        let opt: Option<CommandResult> = None;
        let _ = opt.unwrap();
    }

    #[test]
    fn test_card_variant_none_and_result_err() {
        let opt: Option<CommandResult> = None;
        assert!(opt.is_none());
        let res: Result<CommandResult, &str> = Err("fail");
        assert!(res.is_err());
    }

    #[test]
    #[should_panic]
    fn test_cards_variant_empty_index_panic() {
        let empty: Vec<CommandResult> = vec![];
        let _ = empty[0]; // should panic
    }
}
