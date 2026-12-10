//! The objects a Report finds that no node publishes, each implementing the
//! trait that declares its actions (`crate::Actionable`). What a node
//! publishes implements it where it is declared, `xmip-core-observe`.

use crate::types::{IDENTITY, SEND_PORT, SETTING};
use crate::{Actionable, ObjectType};

/// A Send Port found at its scope, `<node>/SendPort/<Port>`, with its mood.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SendPortObject {
    pub scope: String,
    pub mood: String,
}

impl Actionable for SendPortObject {
    const TYPE: &'static ObjectType = &SEND_PORT;

    fn key(&self) -> String {
        self.scope.clone()
    }

    fn state(&self) -> String {
        self.mood.clone()
    }
}

/// A setting a Report found, by its key in `cluster.xmip`, with the value
/// it has there.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SettingObject {
    pub key: String,
    pub value: String,
}

impl Actionable for SettingObject {
    const TYPE: &'static ObjectType = &SETTING;

    fn key(&self) -> String {
        self.key.clone()
    }

    fn state(&self) -> String {
        self.value.clone()
    }
}

/// A person's identity, the data subject a request names.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct IdentityObject {
    pub subject: String,
}

impl Actionable for IdentityObject {
    const TYPE: &'static ObjectType = &IDENTITY;

    fn key(&self) -> String {
        self.subject.clone()
    }

    fn state(&self) -> String {
        String::new()
    }
}
