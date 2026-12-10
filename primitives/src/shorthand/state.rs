use std::any::Any;
use std::collections::HashMap;
use std::sync::{Arc, Mutex, OnceLock};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use dioxus_core::prelude::*;

#[derive(Copy, Clone, PartialEq, Eq, Debug, Default)]
#[non_exhaustive]
pub enum ComponentState {
    #[default]
    Idle,
    Active,
    Hover,
    Focus,
    Disabled,
    Loading,
    Error,
}

impl ComponentState {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Idle => "idle",
            Self::Active => "active",
            Self::Hover => "hover",
            Self::Focus => "focus",
            Self::Disabled => "disabled",
            Self::Loading => "loading",
            Self::Error => "error",
        }
    }

    pub fn is_disabled(&self) -> bool {
        matches!(self, Self::Disabled | Self::Loading)
    }

    pub fn is_loading(&self) -> bool {
        matches!(self, Self::Loading)
    }

    pub fn is_error(&self) -> bool {
        matches!(self, Self::Error)
    }

    pub fn is_active(&self) -> bool {
        matches!(self, Self::Active)
    }
}

#[derive(Clone, PartialEq, Eq, Debug, Default)]
#[non_exhaustive]
pub enum SaveStateScope {
    #[default]
    Component,
    Route,
    Time(Duration),
    Reload,
}

#[derive(Clone)]
struct StoredEntry {
    value: Arc<dyn Any + Send + Sync>,
    expires_at_ms: Option<u128>,
}

static STATE_STORE: OnceLock<Mutex<HashMap<String, StoredEntry>>> = OnceLock::new();

fn now_ms() -> u128 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis())
        .unwrap_or(0)
}

pub fn use_scoped_state<T>(
    scope: &SaveStateScope,
    key: Option<&str>,
    init: impl FnOnce() -> T,
) -> Signal<T>
where
    T: Clone + PartialEq + Send + Sync + 'static,
{
    let full_key = key.map(|k| match scope {
        SaveStateScope::Route => {
            #[cfg(feature = "router")]
            let route_prefix = dioxus::router::router().full_route_string();
            #[cfg(not(feature = "router"))]
            let route_prefix = String::from("route");
            format!("route:{route_prefix}:{k}")
        }
        SaveStateScope::Time(_) => format!("ttl:{k}"),
        SaveStateScope::Reload => format!("reload:{k}"),
        SaveStateScope::Component => String::new(),
    });

    let sig = use_signal(|| {
        if let (SaveStateScope::Route | SaveStateScope::Time(_), Some(storage_key)) =
            (scope, full_key.as_deref())
        {
            let store = STATE_STORE.get_or_init(|| Mutex::new(HashMap::new()));
            if let Ok(mut guard) = store.lock() {
                if let Some(entry) = guard.get(storage_key) {
                    let expired = entry.expires_at_ms.is_some_and(|exp| now_ms() >= exp);
                    if !expired {
                        if let Some(val) = entry.value.downcast_ref::<T>() {
                            return val.clone();
                        }
                    } else {
                        guard.remove(storage_key);
                    }
                }
            }
        }
        init()
    });

    let scope_cloned = scope.clone();
    use_effect(move || {
        let val = sig.read().clone();
        if let (SaveStateScope::Route | SaveStateScope::Time(_), Some(storage_key)) =
            (&scope_cloned, full_key.as_deref())
        {
            let expires_at_ms = match &scope_cloned {
                SaveStateScope::Time(ttl) => Some(now_ms() + ttl.as_millis()),
                _ => None,
            };
            let store = STATE_STORE.get_or_init(|| Mutex::new(HashMap::new()));
            if let Ok(mut guard) = store.lock() {
                guard.insert(
                    storage_key.to_string(),
                    StoredEntry {
                        value: Arc::new(val),
                        expires_at_ms,
                    },
                );
            }
        }
    });

    sig
}
