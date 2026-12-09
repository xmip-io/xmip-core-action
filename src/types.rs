//! Xmip's own types of object and the actions each declares, once
//! (`super`): what `doc/terminology.md` and ADR-0013 give each act, under
//! the act's own name (ADR-0052, amendment 2026-12-09).

use super::{Action, ActionId, ActionKind, ObjectType};
use crate::order::Act;

/// Who carries out an act: the node that owns the object, at its door.
const AT_THE_NODE: &str = "an Operator, taken by the node that owns it at its door";

/// Who carries out a change to `cluster.xmip`.
const IN_CLUSTER_XMIP: &str = "an Operator, as a change to cluster.xmip signed at its save";

/// Who carries out what changes what a machine trusts (ADR-0034).
const ITS_OWNER: &str = "the machine's owner, who runs it; Xmip runs none of it";

/// Who carries out what is not yet available: no one yet.
const NO_ONE_YET: &str = "no one yet";

/// A Message (`doc/terminology.md`, *Message and Section*): one with no
/// Journey is what the Dead Message Queue finds, no Subscription having
/// matched it; Replay re-publishes it (ADR-0013, *Replay means*).
pub static MESSAGE: ObjectType = ObjectType {
    number: 1,
    word: "message",
    name: "Message",
    called: "a Message",
    audited: "message",
    key: "its identifier",
    actions: &[Action {
        id: ActionId::of(1, 1),
        kind: ActionKind::Act,
        name: "Replay",
        act: Some(Act::Replay),
        says: "Re-published: routed again, with the context it accumulated, against the \
               node's Subscriptions of now; a Journey is opened for each match and the Message \
               leaves the Dead Message Queue, and one that still matches nothing stays.",
        who: AT_THE_NODE,
        when: &["no Journey"],
        otherwise: &[(
            "has Journeys",
            "it has a Journey: Replay re-publishes a Message no Subscription matched",
        )],
    }],
};

/// A Journey (`doc/terminology.md`; ADR-0013): a Message's travel to one
/// Subscription. Failed, it waits in its Send Port's or Work Process's
/// queue for an Operator's Resume, from its last checkpoint, or Dismiss.
pub static JOURNEY: ObjectType = ObjectType {
    number: 2,
    word: "journey",
    name: "Journey",
    called: "a Journey",
    audited: "journey",
    key: "its identifier",
    actions: &[
        Action {
            id: ActionId::of(2, 1),
            kind: ActionKind::Act,
            name: "Resume",
            act: Some(Act::Resume),
            says: "Resumed from its last checkpoint: written Active, its tries begun anew, and \
                   taken up again from the end of its Send Port's or Work Process's queue — or \
                   from its place, where it blocks its sequence.",
            who: AT_THE_NODE,
            when: &["Failed"],
            otherwise: &[("Dismissed", "dismissed: Dismiss is for good")],
        },
        Action {
            id: ActionId::of(2, 2),
            kind: ActionKind::Act,
            name: "Dismiss",
            act: Some(Act::Dismiss),
            says: "Given up for good: written Dismissed, its history, Message and Stream kept, \
                   and taken out of its queue; where its turn failed an Instance, the Instance \
                   ends.",
            who: AT_THE_NODE,
            when: &["Failed"],
            otherwise: &[("Dismissed", "dismissed already")],
        },
    ],
};

/// A Subscription (ADR-0013, amendment 2026-09-30): paused and resumed by
/// an Operator, added and removed only in the TOML configuration of the
/// Xmip Application that draws it.
pub static SUBSCRIPTION: ObjectType = ObjectType {
    number: 3,
    word: "subscription",
    name: "Subscription",
    called: "a Subscription",
    audited: "subscription",
    key: "its configured name",
    actions: &[
        Action {
            id: ActionId::of(3, 1),
            kind: ActionKind::Act,
            name: "Pause",
            act: Some(Act::Pause),
            says: "Held: Messages it matches are held, not picked up; nothing is lost.",
            who: AT_THE_NODE,
            when: &["active"],
            otherwise: &[("paused", "already paused")],
        },
        Action {
            id: ActionId::of(3, 2),
            kind: ActionKind::Act,
            name: "Resume",
            act: Some(Act::Resume),
            says: "What it held is picked up, oldest first.",
            who: AT_THE_NODE,
            when: &["paused"],
            otherwise: &[("active", "not paused")],
        },
    ],
};

/// An Event subscription (ADR-0065, amendment 2026-09-29): paused, resumed
/// or removed by an Operator.
pub static EVENT_SUBSCRIPTION: ObjectType = ObjectType {
    number: 4,
    word: "event-subscription",
    name: "Event subscription",
    called: "an Event subscription",
    audited: "event",
    key: "its number in its node's hub",
    actions: &[
        Action {
            id: ActionId::of(4, 1),
            kind: ActionKind::Act,
            name: "Pause",
            act: Some(Act::Pause),
            says: "Delivery held; its queue keeps filling up to its capacity.",
            who: AT_THE_NODE,
            when: &["active"],
            otherwise: &[("paused", "already paused")],
        },
        Action {
            id: ActionId::of(4, 2),
            kind: ActionKind::Act,
            name: "Resume",
            act: Some(Act::Resume),
            says: "Delivered again, what queued first.",
            who: AT_THE_NODE,
            when: &["paused"],
            otherwise: &[("active", "not paused")],
        },
        Action {
            id: ActionId::of(4, 3),
            kind: ActionKind::Act,
            name: "Remove",
            act: Some(Act::Remove),
            says: "Unsubscribed: no Event reaches it again.",
            who: AT_THE_NODE,
            when: &[],
            otherwise: &[],
        },
    ],
};

/// The two acts the operator boundary carries on what takes work (ADR-0027
/// clause 5), each taken by the node that runs it at its door, as a
/// Subscription's are (ADR-0014, amendment 2026-12-09): a node, a stage of
/// it, a Receive Location, a Send Port or a Work Process. Paused, it takes
/// no new work and carries what it carries already to its end, and its mood
/// is paused until it is resumed. Its state is its mood's word, as the node
/// publishes it (`observe::Health::word`): every other mood is not paused.
const fn held_acts(of: u16) -> [Action; 2] {
    [
        Action {
            id: ActionId::of(of, 1),
            kind: ActionKind::Act,
            name: "Pause",
            act: Some(Act::Pause),
            says: "Held: it takes no new work, and what it carries already is carried to its \
                   end; what arrives waits at its far end or in its queue, nothing lost.",
            who: AT_THE_NODE,
            when: &[],
            otherwise: &[("paused", "already paused")],
        },
        Action {
            id: ActionId::of(of, 2),
            kind: ActionKind::Act,
            name: "Resume",
            act: Some(Act::Resume),
            says: "It takes work again at once, what waited first.",
            who: AT_THE_NODE,
            when: &["paused"],
            otherwise: &[
                ("fine", "not paused"),
                ("working", "not paused"),
                ("stressed", "not paused"),
                ("exhausted", "not paused"),
                ("done", "not paused"),
                ("holding", "not paused"),
            ],
        },
    ]
}

/// A Send Port, by its scope `<node>/SendPort/<Port>`.
pub static SEND_PORT: ObjectType = ObjectType {
    number: 5,
    word: "send-port",
    name: "Send Port",
    called: "a Send Port",
    audited: "send-port",
    key: "its scope",
    actions: &held_acts(5),
};

/// A Receive Location, by its scope
/// `<node>/ReceivePort/<Port>/ReceiveLocation/<Location>`.
pub static RECEIVE_LOCATION: ObjectType = ObjectType {
    number: 6,
    word: "receive-location",
    name: "Receive Location",
    called: "a Receive Location",
    audited: "receive-location",
    key: "its scope",
    actions: &held_acts(6),
};

/// A setting, by its key in `cluster.xmip`: changed only there, never on a
/// running node (ADR-0031; a node refuses a hand edit of its slice).
pub static SETTING: ObjectType = ObjectType {
    number: 7,
    word: "setting",
    name: "Setting",
    called: "a setting",
    audited: "setting",
    key: "its key in cluster.xmip",
    actions: &[Action {
        id: ActionId::of(7, 1),
        kind: ActionKind::Configure,
        name: "Configure",
        act: None,
        says: "A change to cluster.xmip: the setting made to say what is proposed, signed as \
               cluster.xmip is saved and rolled out as every change is; no running node is \
               patched.",
        who: IN_CLUSTER_XMIP,
        when: &[],
        otherwise: &[],
    }],
};

/// A person's identity, the data subject of GDPR (ADR-0072, *Erasure is of
/// the identity*).
pub static IDENTITY: ObjectType = ObjectType {
    number: 8,
    word: "identity",
    name: "Identity",
    called: "a person's identity",
    audited: "identity",
    key: "the data subject",
    actions: &[
        Action {
            id: ActionId::of(8, 1),
            kind: ActionKind::NotYetAvailable,
            name: "Export",
            act: None,
            says: "Not yet available in Xmip: finding one person's data and handing it to them \
                   (GDPR Articles 15 and 20).",
            who: NO_ONE_YET,
            when: &[],
            otherwise: &[],
        },
        Action {
            id: ActionId::of(8, 2),
            kind: ActionKind::NotYetAvailable,
            name: "Erase",
            act: None,
            says: "Not yet available in Xmip: erasing a person's identity, its key deleted so it \
                   is unreadable wherever it was written, the data left to retention (GDPR \
                   Article 17; ADR-0072).",
            who: NO_ONE_YET,
            when: &[],
            otherwise: &[],
        },
    ],
};

/// A firewall crossing: one way a node's traffic crosses a machine's
/// firewall, from where to where on which port.
pub static FIREWALL_CROSSING: ObjectType = ObjectType {
    number: 9,
    word: "firewall-crossing",
    name: "Firewall crossing",
    called: "a firewall crossing",
    audited: "firewall-crossing",
    key: "where it crosses from, to and on which port",
    actions: &[
        Action {
            id: ActionId::of(9, 1),
            kind: ActionKind::Outside,
            name: "Open",
            act: None,
            says: "Opened in the machine's firewall by its owner: Xmip says what to open and \
                   who runs it, and runs nothing, as whatever changes what a machine trusts is \
                   its owner's to run (ADR-0034).",
            who: ITS_OWNER,
            when: &[],
            otherwise: &[],
        },
        Action {
            id: ActionId::of(9, 2),
            kind: ActionKind::Outside,
            name: "Close",
            act: None,
            says: "Closed in the machine's firewall by its owner: Xmip says what to close and \
                   who runs it, and runs nothing (ADR-0034).",
            who: ITS_OWNER,
            when: &[],
            otherwise: &[],
        },
    ],
};

/// A node, by its scope `xmip:///<cluster>/node/<name>`: held whole, every
/// stage of it.
pub static NODE: ObjectType = ObjectType {
    number: 10,
    word: "node",
    name: "Node",
    called: "a node",
    audited: "node",
    key: "its scope",
    actions: &held_acts(10),
};

/// A stage of a node, by a scope where it begins, one of its kinds bare
/// beneath the node: `<node>/ReceivePort`, `<node>/WorkProcess` or
/// `<node>/SendPort`, and the others `node::Stage::begins` lists: held
/// whole, every Location, Work Process or Send Port of it.
pub static STAGE: ObjectType = ObjectType {
    number: 11,
    word: "stage",
    name: "Stage",
    called: "a stage",
    audited: "stage",
    key: "its scope",
    actions: &held_acts(11),
};

/// A Work Process a node runs, by its scope `<node>/WorkProcess/<Work
/// Process>`.
pub static WORK_PROCESS: ObjectType = ObjectType {
    number: 12,
    word: "work-process",
    name: "Work Process",
    called: "a Work Process",
    audited: "work-process",
    key: "its scope",
    actions: &held_acts(12),
};

/// The types whose Pause and Resume hold what takes work, from the node down
/// (`held_acts`): the one place a node pauses any of them (ADR-0014,
/// amendment 2026-12-09).
pub static HELD: [&ObjectType; 5] = [&NODE, &STAGE, &RECEIVE_LOCATION, &WORK_PROCESS, &SEND_PORT];

/// Every type Xmip declares, in the order a surface lists them.
pub static TYPES: [&ObjectType; 12] = [
    &MESSAGE,
    &JOURNEY,
    &SUBSCRIPTION,
    &EVENT_SUBSCRIPTION,
    &SEND_PORT,
    &RECEIVE_LOCATION,
    &NODE,
    &STAGE,
    &WORK_PROCESS,
    &SETTING,
    &IDENTITY,
    &FIREWALL_CROSSING,
];
