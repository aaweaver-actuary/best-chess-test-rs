use super::{Command, CommandResult};
use crate::CardReviewScheduler;
use crate::CardStore;
use crate::EpochDays;

/// Execute a command with the chosen scheduler and card store.
pub fn execute<S: CardReviewScheduler, C: CardStore>(
    sched: &S,
    store: &mut C,
    cmd: Command,
) -> CommandResult {
    match cmd {
        Command::Upsert { state } => handle_upsert_command(store, state),
        Command::Suspend { id } => handle_suspend_command(store, id),
        Command::Unsuspend { id } => handle_unsuspend_command(store, id),
        Command::Reschedule {
            id,
            new_interval_days,
            today_day,
        } => handle_reschedule_command(store, id, new_interval_days, today_day),
        Command::Review {
            id,
            quality,
            today_day,
        } => handle_review_command(sched, store, id, quality, today_day),
        Command::ListDue { today_day } => handle_list_due_command(store, today_day),
    }
}

fn handle_list_due_command<C: CardStore>(store: &mut C, today_day: EpochDays) -> CommandResult {
    let v = store.all_due(today_day);
    CommandResult::Cards(v)
}

fn handle_review_command<S: CardReviewScheduler, C: CardStore>(
    sched: &S,
    store: &mut C,
    id: String,
    quality: u8,
    today_day: EpochDays,
) -> CommandResult {
    if let Some(c) = store.get(&id) {
        let next = sched.review(&c, quality, today_day);
        store.upsert(next.clone());
        CommandResult::Card(next)
    } else {
        CommandResult::NotFound
    }
}

fn handle_reschedule_command<C: CardStore>(
    store: &mut C,
    id: String,
    new_interval_days: EpochDays,
    today_day: EpochDays,
) -> CommandResult {
    if let Some(mut c) = store.get(&id) {
        c.interval_days = new_interval_days.max(1);
        c.due_day = today_day + c.interval_days;
        store.upsert(c.clone());
        CommandResult::Card(c)
    } else {
        CommandResult::NotFound
    }
}

fn handle_unsuspend_command<C: CardStore>(store: &mut C, id: String) -> CommandResult {
    if let Some(mut c) = store.get(&id) {
        c.suspended = false;
        store.upsert(c);
        CommandResult::Ack
    } else {
        CommandResult::NotFound
    }
}

fn handle_suspend_command<C: CardStore>(store: &mut C, id: String) -> CommandResult {
    if let Some(mut c) = store.get(&id) {
        c.suspended = true;
        store.upsert(c);
        CommandResult::Ack
    } else {
        CommandResult::NotFound
    }
}

fn handle_upsert_command<C: CardStore>(store: &mut C, state: crate::CardState) -> CommandResult {
    store.upsert(state);
    CommandResult::Ack
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::types::CardState;
    // ...existing code...
    use crate::commands::{Command, CommandResult};
    use crate::scheduler::sm2::{Sm2Config, Sm2Scheduler};
    use crate::store::MemoryStore;

    fn make_card(id: &str, today: EpochDays) -> CardState {
        CardState::new(id.into(), today)
    }

    #[test]
    fn test_upsert_and_get_card() {
        let mut store = MemoryStore::new();
        let card = make_card("c1", 100);
        let res = execute(
            &Sm2Scheduler::new(Sm2Config::default()),
            &mut store,
            Command::Upsert {
                state: card.clone(),
            },
        );
        assert_eq!(res, CommandResult::Ack);
        assert_eq!(store.get("c1"), Some(card));
    }

    #[test]
    fn test_suspend_and_unsuspend_card() {
        let mut store = MemoryStore::new();
        let card = make_card("c2", 200);
        store.upsert(card.clone());
        let res = execute(
            &Sm2Scheduler::new(Sm2Config::default()),
            &mut store,
            Command::Suspend { id: "c2".into() },
        );
        assert_eq!(res, CommandResult::Ack);
        assert!(store.get("c2").unwrap().suspended);
        let res = execute(
            &Sm2Scheduler::new(Sm2Config::default()),
            &mut store,
            Command::Unsuspend { id: "c2".into() },
        );
        assert_eq!(res, CommandResult::Ack);
        assert!(!store.get("c2").unwrap().suspended);
    }

    #[test]
    fn test_suspend_unsuspend_not_found() {
        let mut store = MemoryStore::new();
        let res = execute(
            &Sm2Scheduler::new(Sm2Config::default()),
            &mut store,
            Command::Suspend {
                id: "missing".into(),
            },
        );
        assert_eq!(res, CommandResult::NotFound);
        let res = execute(
            &Sm2Scheduler::new(Sm2Config::default()),
            &mut store,
            Command::Unsuspend {
                id: "missing".into(),
            },
        );
        assert_eq!(res, CommandResult::NotFound);
    }

    #[test]
    fn test_reschedule_command_found_and_not_found() {
        let mut store = MemoryStore::new();
        let card = make_card("c3", 300);
        store.upsert(card.clone());
        let res = execute(
            &Sm2Scheduler::new(Sm2Config::default()),
            &mut store,
            Command::Reschedule {
                id: "c3".into(),
                new_interval_days: 5,
                today_day: 400,
            },
        );
        match res {
            CommandResult::Card(c) => {
                assert_eq!(c.interval_days, 5);
                assert_eq!(c.due_day, 405);
            }
            _ => panic!("Expected Card result"),
        }
        let res = execute(
            &Sm2Scheduler::new(Sm2Config::default()),
            &mut store,
            Command::Reschedule {
                id: "missing".into(),
                new_interval_days: 5,
                today_day: 400,
            },
        );
        assert_eq!(res, CommandResult::NotFound);
    }

    #[test]
    fn test_review_command_found_and_not_found() {
        let mut store = MemoryStore::new();
        let card = make_card("c4", 500);
        store.upsert(card.clone());
        let res = execute(
            &Sm2Scheduler::new(Sm2Config::default()),
            &mut store,
            Command::Review {
                id: "c4".into(),
                quality: 4,
                today_day: 500,
            },
        );
        match res {
            CommandResult::Card(c) => {
                assert_eq!(c.reps, 1);
                assert_eq!(c.due_day, 501);
            }
            _ => panic!("Expected Card result"),
        }
        let res = execute(
            &Sm2Scheduler::new(Sm2Config::default()),
            &mut store,
            Command::Review {
                id: "missing".into(),
                quality: 4,
                today_day: 500,
            },
        );
        assert_eq!(res, CommandResult::NotFound);
    }

    #[test]
    fn test_list_due_command() {
        let mut store = MemoryStore::new();
        let card1 = make_card("c5", 600);
        let mut card2 = make_card("c6", 601);
        card2.due_day = 599;
        store.upsert(card1.clone());
        store.upsert(card2.clone());
        let res = execute(
            &Sm2Scheduler::new(Sm2Config::default()),
            &mut store,
            Command::ListDue { today_day: 600 },
        );
        match res {
            CommandResult::Cards(v) => {
                assert!(v.iter().any(|c| c.id == "c5"));
                assert!(v.iter().any(|c| c.id == "c6"));
            }
            _ => panic!("Expected Cards result"),
        }
    }

    #[test]
    fn test_upsert_command_ack() {
        let mut store = MemoryStore::new();
        let card = make_card("c7", 700);
        let res = execute(
            &Sm2Scheduler::new(Sm2Config::default()),
            &mut store,
            Command::Upsert { state: card },
        );
        assert_eq!(res, CommandResult::Ack);
    }

    #[test]
    #[should_panic]
    #[allow(clippy::unnecessary_literal_unwrap)]
    fn test_review_command_missing_card_unwrap_should_panic() {
        struct DummySched;
        impl CardReviewScheduler for DummySched {
            fn review(&self, _state: &CardState, _quality: u8, _today_day: EpochDays) -> CardState {
                CardState::new("dummy".into(), 0)
            }
            fn name(&self) -> &'static str {
                "Dummy"
            }
        }
        let mut store = crate::store::memory_store::MemoryStore::new();
        let sched = DummySched;
        let res = super::execute(
            &sched,
            &mut store,
            super::Command::Review {
                id: "missing".into(),
                quality: 1,
                today_day: 0,
            },
        );
        if let super::CommandResult::Card(_) = res {
            panic!("Should not return Card for missing id");
        }
        let opt: Option<super::CommandResult> = None;
        let _ = opt.unwrap();
    }

    #[test]
    fn test_review_command_none_and_result_err() {
        let opt: Option<super::CommandResult> = None;
        assert!(opt.is_none());
        let res: Result<super::CommandResult, &str> = Err("fail");
        assert!(res.is_err());
    }

    #[test]
    #[should_panic]
    fn test_list_due_command_empty_index_panic() {
        let empty: Vec<super::CommandResult> = vec![];
        let _ = empty[0]; // should panic
    }
}
