use super::*;
use std::assert_matches;

#[test]
fn every_action_is_found_by_its_identifier_and_crosses_as_one_integer() {
    let mut seen = std::collections::BTreeSet::new();
    for of in TYPES {
        assert!(of.number < MODULE_TYPES, "{}", of.word);
        assert_eq!(ObjectType::named(of.word), Some(of));
        assert!(!of.actions.is_empty(), "{} declares its actions", of.word);
        for action in of.actions {
            assert_eq!(action.id.of, of.number, "{}", action.name);
            assert!(seen.insert(action.id), "{:?} is one action", action.id);
            assert_eq!(ActionId::from_wire(action.id.wire()), action.id);
            let (found, declared) = action.id.declared().expect("declared");
            assert_eq!((found.word, declared.name), (of.word, action.name));
            assert_eq!(action.kind == ActionKind::Act, action.act.is_some());
            assert!(!action.says.is_empty() && !action.who.is_empty());
        }
    }
    assert_eq!(ActionId::of(MODULE_TYPES, 1).declared(), None);
    assert_eq!(ActionId::of(1, 9).declared(), None);
}

#[test]
fn a_kind_is_its_word_and_its_number() {
    let words: Vec<&str> = ActionKind::ALL.iter().map(|kind| kind.word()).collect();
    assert_eq!(words, ["act", "configure", "outside", "not-yet-available"]);
    for kind in ActionKind::ALL {
        assert_eq!(ActionKind::numbered(kind.number()), Some(kind));
    }
    assert_eq!(ActionKind::numbered(4), None);
}

#[test]
fn each_existing_act_is_on_the_type_terminology_gives_it() {
    let acts = |of: &ObjectType| -> Vec<(&str, Option<Act>)> {
        of.actions.iter().map(|a| (a.name, a.act)).collect()
    };
    assert_eq!(acts(&MESSAGE), [("Replay", Some(Act::Replay))]);
    assert_eq!(
        acts(&JOURNEY),
        [
            ("Resume", Some(Act::Resume)),
            ("Dismiss", Some(Act::Dismiss))
        ]
    );
    assert_eq!(
        acts(&SUBSCRIPTION),
        [("Pause", Some(Act::Pause)), ("Resume", Some(Act::Resume))]
    );
    assert_eq!(acts(&EVENT_SUBSCRIPTION).len(), 3);
    assert_eq!(SUBSCRIPTION.takes(Act::Pause), Ok(Act::Pause));
    let removed = SUBSCRIPTION.takes(Act::Remove).expect_err("refused");
    assert!(
        removed.contains("its actions are Pause, Resume"),
        "{removed}"
    );
    assert_matches!(MESSAGE.takes(Act::Dismiss), Err(_));
    assert_eq!(JOURNEY.audit(Act::Resume), "journey.resume");
    assert_eq!(MESSAGE.audit(Act::Replay), "message.replay");
    assert_eq!(EVENT_SUBSCRIPTION.audit(Act::Remove), "event.remove");
    assert_eq!(SUBSCRIPTION.audit(Act::Pause), "subscription.pause");
}

#[test]
fn what_takes_work_is_paused_and_resumed_at_its_node_s_door() {
    for of in HELD {
        assert_eq!(
            TYPES.iter().filter(|one| one.number == of.number).count(),
            1
        );
        let acts: Vec<(&str, ActionKind, Option<Act>)> =
            of.actions.iter().map(|a| (a.name, a.kind, a.act)).collect();
        assert_eq!(
            acts,
            [
                ("Pause", ActionKind::Act, Some(Act::Pause)),
                ("Resume", ActionKind::Act, Some(Act::Resume))
            ],
            "{}",
            of.word
        );
        assert_eq!(of.actions[0].applies("fine"), Ok(()));
        assert_eq!(
            of.actions[0].applies("paused"),
            Err("already paused".into())
        );
        assert_eq!(of.actions[1].applies("paused"), Ok(()));
        // Every mood a node publishes but paused is not paused.
        for mood in [
            "fine",
            "working",
            "stressed",
            "exhausted",
            "done",
            "holding",
        ] {
            assert_eq!(of.actions[0].applies(mood), Ok(()), "{mood}");
            assert_eq!(
                of.actions[1].applies(mood),
                Err("not paused".into()),
                "{mood}"
            );
        }
    }
    assert_eq!(NODE.audit(Act::Pause), "node.pause");
    assert_eq!(WORK_PROCESS.audit(Act::Resume), "work-process.resume");
}

#[test]
fn what_no_node_takes_is_said_by_its_kind() {
    for action in IDENTITY.actions {
        assert_eq!(action.kind, ActionKind::NotYetAvailable);
        assert!(action.says.starts_with("Not yet available in Xmip"));
    }
    assert_eq!(SETTING.actions[0].kind, ActionKind::Configure);
    assert!(
        SETTING.actions[0]
            .says
            .contains("no running node is patched")
    );
    for action in FIREWALL_CROSSING.actions {
        assert_eq!(action.kind, ActionKind::Outside);
        assert!(action.who.contains("owner"), "{}", action.who);
    }
}

#[test]
fn an_action_greys_a_state_it_does_not_apply_in_with_the_reason() {
    assert_eq!(
        JOURNEY.actions[0].applies("Dismissed"),
        Err("dismissed: Dismiss is for good".into())
    );
    assert_matches!(JOURNEY.actions[0].applies("Active"), Err(_));
    assert_eq!(JOURNEY.actions[0].applies("Failed"), Ok(()));
    assert_matches!(MESSAGE.actions[0].applies("has Journeys"), Err(_));
    // A Send Port's key is the scope it was found at, as it was found: no
    // cluster or node is read from it, so none is named here.
    let found_at = "the scope the Send Port was found at";
    let port = SendPortObject {
        scope: found_at.to_string(),
        mood: "fine".to_string(),
    };
    assert_eq!(port.key(), found_at);
    assert_eq!(port.applies(&SEND_PORT.actions[0]), Ok(()));
    assert_eq!(
        port.applies(&SEND_PORT.actions[1]),
        Err("not paused".into())
    );
}

#[test]
fn an_action_is_found_by_its_name_on_its_type() {
    assert_eq!(
        JOURNEY.action("resume").map(|a| a.id),
        Ok(ActionId::of(2, 1))
    );
    let retried = JOURNEY.action("Retry").expect_err("no Retry");
    assert!(
        retried.contains("its actions are Resume, Dismiss"),
        "{retried}"
    );
}
