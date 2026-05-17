use regex::Regex;
use ruma::api::appservice::{Namespace, Namespaces};

use crate::error::{Error, Result};

#[derive(Debug, Clone)]
pub struct NamespacesCache {
    pub users: Vec<NamespaceCache>,
    pub aliases: Vec<NamespaceCache>,
    pub rooms: Vec<NamespaceCache>,
}

#[derive(Debug, Clone)]
pub struct NamespaceCache {
    pub exclusive: bool,
    pub regex: Regex,
}

impl TryFrom<Namespace> for NamespaceCache {
    type Error = Error;

    fn try_from(value: Namespace) -> Result<Self> {
        Ok(Self {
            exclusive: value.exclusive,
            regex: Regex::new(&value.regex)?,
        })
    }
}

impl TryFrom<Namespaces> for NamespacesCache {
    type Error = Error;

    fn try_from(value: Namespaces) -> Result<Self> {
        Ok(Self {
            users: value
                .users
                .into_iter()
                .map(TryFrom::try_from)
                .collect::<Result<Vec<_>>>()?,
            aliases: value
                .aliases
                .into_iter()
                .map(TryFrom::try_from)
                .collect::<Result<Vec<_>>>()?,
            rooms: value
                .rooms
                .into_iter()
                .map(TryFrom::try_from)
                .collect::<Result<Vec<_>>>()?,
        })
    }
}
