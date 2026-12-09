//! What an operator sees before confirming an action on objects (ADR-0052,
//! amendment 2026-12-09: preview, then confirm, then the result per
//! object): for each object whether the action applies to it and why not,
//! and the one sentence a confirmation asks. Said once here, so every
//! surface greys and asks in the same words.

use std::fmt;

use super::{Action, ActionId, ActionKind, ObjectType};

/// One object as a preview reads it: what it is called and the state it
/// was found in.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Found<'a> {
    pub target: &'a str,
    pub state: &'a str,
}

/// A preview: the type and its action, the sentence a confirmation asks,
/// and per object, in order, why it does not apply where it does not.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Preview {
    pub of: &'static ObjectType,
    pub action: &'static Action,
    pub asks: String,
    pub objects: Vec<Result<(), String>>,
}

impl Preview {
    /// How many of the objects it applies to.
    #[must_use]
    pub fn acts(&self) -> usize {
        self.objects.iter().filter(|one| one.is_ok()).count()
    }
}

/// The preview of the action `id` on `found`, where Xmip declares it. An
/// action that is no act applies to none, each greyed in its own words.
#[must_use]
pub fn preview(id: ActionId, found: &[Found<'_>]) -> Option<Preview> {
    let (of, action) = id.declared()?;
    let objects: Vec<Result<(), String>> = found
        .iter()
        .map(|one| {
            if action.kind == ActionKind::Act {
                action.applies(one.state)
            } else {
                Err(action.says.to_string())
            }
        })
        .collect();
    let acts = objects.iter().filter(|one| one.is_ok()).count();
    let asks = asks(of, action, found, acts);
    Some(Preview {
        of,
        action,
        asks,
        objects,
    })
}

/// The sentence a confirmation asks: `Replay the Message 0193…?`, `Pause
/// 2 of the 3 Subscriptions selected? 1 does not apply.`, or why none can
/// be.
fn asks(of: &ObjectType, action: &Action, found: &[Found<'_>], acts: usize) -> String {
    let (name, all) = (action.name, found.len());
    let many = Plural(of.name);
    if action.kind != ActionKind::Act {
        return format!("{name} is not taken at a node: {}", action.says);
    }
    match (acts, all) {
        (0, 0) => format!("{name}: no {many} selected."),
        (0, _) => format!("{name} applies to none of the {many} selected."),
        (1, 1) => format!("{name} the {} '{}'?", of.name, found[0].target),
        (_, _) if acts == all => format!("{name} the {all} {many} selected?"),
        (_, _) => format!(
            "{name} {acts} of the {all} {many} selected? {} {} not apply.",
            all - acts,
            if all - acts == 1 { "does" } else { "do" }
        ),
    }
}

/// A type's name, more than one: `Messages`, `Journeys`, `Identities`,
/// `Work Processes`; written where the sentence is, never made a string of
/// its own first.
struct Plural<'a>(&'a str);

impl fmt::Display for Plural<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let name = self.0;
        if name.ends_with('s') {
            return write!(f, "{name}es");
        }
        match name.strip_suffix('y') {
            Some(stem) if !stem.ends_with(['a', 'e', 'o', 'u']) => write!(f, "{stem}ies"),
            _ => write!(f, "{name}s"),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{FIREWALL_CROSSING, MESSAGE, SEND_PORT, SUBSCRIPTION};
    use std::assert_matches;

    fn found<'a>(target: &'a str, state: &'a str) -> Found<'a> {
        Found { target, state }
    }

    #[test]
    fn a_preview_greys_each_object_with_why_and_asks_one_sentence() {
        let pause = SUBSCRIPTION.actions[0].id;
        let seen = preview(
            pause,
            &[found("Orders", "active"), found("Billing", "paused")],
        )
        .expect("declared");
        assert_eq!(seen.acts(), 1);
        assert_eq!(seen.objects[0], Ok(()));
        assert_matches!(seen.objects[1], Err(_));
        assert_eq!(
            seen.asks,
            "Pause 1 of the 2 Subscriptions selected? 1 does not apply."
        );

        let one = preview(MESSAGE.actions[0].id, &[found("m1", "no Journey")]).expect("declared");
        assert_eq!(one.asks, "Replay the Message 'm1'?");
    }

    #[test]
    fn what_no_node_takes_applies_to_no_object_in_its_own_words() {
        let close = FIREWALL_CROSSING.actions[1].id;
        let seen = preview(close, &[found("443", "open")]).expect("declared");
        assert_eq!(seen.acts(), 0);
        assert_eq!(
            seen.objects[0],
            Err(FIREWALL_CROSSING.actions[1].says.to_string())
        );
        let resume = preview(SEND_PORT.actions[1].id, &[found("Out", "fine")]).expect("declared");
        assert_eq!(resume.acts(), 0, "{}", resume.asks);
        assert_eq!(resume.objects[0], Err("not paused".to_string()));
        assert_eq!(Plural("Identity").to_string(), "Identities");
        assert_eq!(Plural("Work Process").to_string(), "Work Processes");
        assert_eq!(Plural("Journey").to_string(), "Journeys");
        assert_matches!(preview(ActionId::from_wire(0x0001_0063), &[]), None);
    }
}
