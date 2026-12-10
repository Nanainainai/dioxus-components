use crate::shorthand::ComponentState;
use std::any::Any;
use std::cell::RefCell;
use std::collections::{HashMap, HashSet};
use std::fmt;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Arc;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use dioxus_core::prelude::*;
use dioxus_vdom::AttributeValue;

pub struct CustomSignalPayload {
    value: Arc<dyn Any + Send + Sync>,
    compare: Option<fn(&(dyn Any + Send + Sync), &(dyn Any + Send + Sync)) -> bool>,
    type_name: &'static str,
}

impl Clone for CustomSignalPayload {
    fn clone(&self) -> Self {
        Self {
            value: Arc::clone(&self.value),
            compare: self.compare,
            type_name: self.type_name,
        }
    }
}

impl fmt::Debug for CustomSignalPayload {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("CustomSignalPayload")
            .field("type_name", &self.type_name)
            .field("value_equality", &self.compare.is_some())
            .finish()
    }
}

impl PartialEq for CustomSignalPayload {
    fn eq(&self, other: &Self) -> bool {
        if self.value.as_ref().type_id() != other.value.as_ref().type_id() {
            return false;
        }

        match (self.compare, other.compare) {
            (Some(compare), Some(_)) => compare(self.value.as_ref(), other.value.as_ref()),
            _ => Arc::ptr_eq(&self.value, &other.value),
        }
    }
}

impl Eq for CustomSignalPayload {}

fn compare_custom<T: Any + Send + Sync + Eq>(
    left: &(dyn Any + Send + Sync),
    right: &(dyn Any + Send + Sync),
) -> bool {
    match (left.downcast_ref::<T>(), right.downcast_ref::<T>()) {
        (Some(left), Some(right)) => left == right,
        _ => false,
    }
}

#[derive(Clone, Debug, Default)]
pub enum SignalPayload {
    #[default]
    None,
    Bool(bool),
    String(String),
    I32(i32),
    Custom(CustomSignalPayload),
    InherentComponentValue,
}

impl SignalPayload {
    /// Creates a custom payload with identity-based equality.
    pub fn custom<T: Any + Send + Sync>(value: T) -> Self {
        Self::Custom(CustomSignalPayload {
            value: Arc::new(value),
            compare: None,
            type_name: std::any::type_name::<T>(),
        })
    }

    /// Creates a custom payload with value-based equality.
    pub fn custom_eq<T: Any + Send + Sync + Eq>(value: T) -> Self {
        Self::Custom(CustomSignalPayload {
            value: Arc::new(value),
            compare: Some(compare_custom::<T>),
            type_name: std::any::type_name::<T>(),
        })
    }

    /// Extracts a reference to a custom payload of the requested type.
    pub fn downcast_ref<T: Any>(&self) -> Option<&T> {
        match self {
            Self::Custom(value) => value.value.downcast_ref::<T>(),
            _ => None,
        }
    }

    /// Extracts a boolean payload if present.
    pub fn as_bool(&self) -> Option<bool> {
        match self {
            Self::Bool(value) => Some(*value),
            _ => None,
        }
    }

    /// Extracts a string payload if present.
    pub fn as_str(&self) -> Option<&str> {
        match self {
            Self::String(value) => Some(value.as_str()),
            _ => None,
        }
    }

    /// Extracts an i32 payload if present.
    pub fn as_i32(&self) -> Option<i32> {
        match self {
            Self::I32(value) => Some(*value),
            _ => None,
        }
    }
}

impl PartialEq for SignalPayload {
    fn eq(&self, other: &Self) -> bool {
        match (self, other) {
            (Self::None, Self::None) => true,
            (Self::Bool(a), Self::Bool(b)) => a == b,
            (Self::String(a), Self::String(b)) => a == b,
            (Self::I32(a), Self::I32(b)) => a == b,
            (Self::Custom(a), Self::Custom(b)) => a == b,
            (Self::InherentComponentValue, Self::InherentComponentValue) => true,
            _ => false,
        }
    }
}

impl Eq for SignalPayload {}

#[derive(Clone, PartialEq, Eq, Debug, Default)]
pub enum SignalScope {
    #[default]
    Global,
    Component(String),
    File(String),
    Dir(String),
    HasAttribute {
        key: String,
        value: Option<String>,
    },
    All(Vec<SignalScope>),
    Any(Vec<SignalScope>),
}

#[derive(Clone, PartialEq, Eq, Debug, Default)]
pub enum EmissionCondition {
    #[default]
    OnClick,
    OnHover,
    OnFocus,
    OnToggle,
    OnChecked,
    OnUnchecked,
    OnChange,
    OnOpen,
    OnClose,
    OnSelfSignalReceived(String),
    Any(Vec<EmissionCondition>),
    All(Vec<EmissionCondition>),
}

#[derive(Copy, Clone, PartialEq, Eq, Debug, Default)]
pub enum SignalKind {
    #[default]
    Persistent,
    PersistentAcrossReload,
    OneShot,
    Timed(Duration),
}

#[derive(Clone, PartialEq, Debug)]
pub struct EmitSignal {
    pub name: String,
    pub payload: SignalPayload,
    pub scope: SignalScope,
    pub emission_condition: EmissionCondition,
    pub kind: SignalKind,
    pub mut_permission: bool,
    pub allow_self_delivery: bool,
    pub public_emission: bool,
    pub public_receiving: bool,
}

impl EmitSignal {
    pub fn new(name: impl Into<String>, scope: SignalScope) -> Self {
        Self {
            name: name.into(),
            payload: SignalPayload::None,
            scope,
            emission_condition: EmissionCondition::OnClick,
            kind: SignalKind::Persistent,
            mut_permission: false,
            allow_self_delivery: false,
            public_emission: false,
            public_receiving: false,
        }
    }

    pub fn with_payload(mut self, payload: SignalPayload) -> Self {
        self.payload = payload;
        self
    }

    pub fn on(mut self, condition: EmissionCondition) -> Self {
        self.emission_condition = condition;
        self
    }

    pub fn with_kind(mut self, kind: SignalKind) -> Self {
        self.kind = kind;
        self
    }

    pub fn allow_mut(mut self, allow: bool) -> Self {
        self.mut_permission = allow;
        self
    }

    /// Controls whether the emitting component instance can also receive this signal.
    pub fn allow_self_delivery(mut self, allow: bool) -> Self {
        self.allow_self_delivery = allow;
        self
    }

    /// Makes this signal's emission and reception transactions public.
    pub fn public_transaction(mut self, public: bool) -> Self {
        self.public_emission = public;
        self.public_receiving = public;
        self
    }

    /// Makes this signal's emission visible to other components.
    pub fn public_emission(mut self, public: bool) -> Self {
        self.public_emission = public;
        self
    }

    /// Makes this signal's reception visible to other components.
    pub fn public_receiving(mut self, public: bool) -> Self {
        self.public_receiving = public;
        self
    }
}

#[derive(Clone, PartialEq)]
pub struct SignalSubscription {
    pub name: String,
    pub handler: Callback<SignalPayload>,
}

impl SignalSubscription {
    pub fn new(name: impl Into<String>, handler: Callback<SignalPayload>) -> Self {
        Self {
            name: name.into(),
            handler,
        }
    }
}

/// A property update operation registered by a component.
///
/// The component supplies the setter so the signal system does not need to
/// know how that component stores or controls its properties.
#[derive(Clone, PartialEq)]
pub struct PropertyBinding {
    pub signal_name: String,
    pub property: String,
    pub setter: Callback<SignalPayload>,
}

impl PropertyBinding {
    pub fn new(
        signal_name: impl Into<String>,
        property: impl Into<String>,
        setter: Callback<SignalPayload>,
    ) -> Self {
        Self {
            signal_name: signal_name.into(),
            property: property.into(),
            setter,
        }
    }

    /// Creates a typed boolean property binding that validates the incoming payload.
    pub fn bind_bool(
        signal_name: impl Into<String>,
        property: impl Into<String>,
        setter: Callback<bool>,
    ) -> Self {
        let signal = signal_name.into();
        let prop = property.into();
        let signal_for_warn = signal.clone();
        let prop_for_warn = prop.clone();
        Self::new(
            signal,
            prop,
            Callback::new(move |payload: SignalPayload| {
                if let Some(value) = payload.as_bool() {
                    setter.call(value);
                } else {
                    tracing::warn!(
                        "Signal `{signal_for_warn}` expected Bool payload for `{prop_for_warn}`, got {payload:?}"
                    );
                }
            }),
        )
    }

    /// Creates a typed string property binding that validates the incoming payload.
    pub fn bind_string(
        signal_name: impl Into<String>,
        property: impl Into<String>,
        setter: Callback<String>,
    ) -> Self {
        let signal = signal_name.into();
        let prop = property.into();
        let signal_for_warn = signal.clone();
        let prop_for_warn = prop.clone();
        Self::new(
            signal,
            prop,
            Callback::new(move |payload: SignalPayload| {
                if let Some(value) = payload.as_str() {
                    setter.call(value.to_string());
                } else {
                    tracing::warn!(
                        "Signal `{signal_for_warn}` expected String payload for `{prop_for_warn}`, got {payload:?}"
                    );
                }
            }),
        )
    }

    /// Creates a typed integer property binding that validates the incoming payload.
    pub fn bind_i32(
        signal_name: impl Into<String>,
        property: impl Into<String>,
        setter: Callback<i32>,
    ) -> Self {
        let signal = signal_name.into();
        let prop = property.into();
        let signal_for_warn = signal.clone();
        let prop_for_warn = prop.clone();
        Self::new(
            signal,
            prop,
            Callback::new(move |payload: SignalPayload| {
                if let Some(value) = payload.as_i32() {
                    setter.call(value);
                } else {
                    tracing::warn!(
                        "Signal `{signal_for_warn}` expected I32 payload for `{prop_for_warn}`, got {payload:?}"
                    );
                }
            }),
        )
    }
}

/// Unique runtime identifier for a mounted component instance.
#[derive(Copy, Clone, PartialEq, Eq, Hash, Debug)]
pub struct ComponentInstanceId(pub u64);

/// Errors returned when looking up a single component instance by declared ID.
#[derive(Clone, PartialEq, Eq, Debug)]
pub enum LookupError {
    NotFound,
    Ambiguous(usize),
}

/// A publicly observable signal transaction.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct SignalTransaction {
    pub signal_name: String,
    pub payload: SignalPayload,
    pub revision: u64,
    pub component_id: Option<String>,
    pub instance_id: ComponentInstanceId,
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub(crate) struct ReceivedSignalEntry {
    pub(crate) payload: SignalPayload,
    pub(crate) kind: SignalKind,
    pub(crate) mut_permission: bool,
    pub(crate) expires_at_ms: Option<u128>,
    pub(crate) revision: u64,
}

impl ReceivedSignalEntry {
    pub(crate) fn is_active(&self) -> bool {
        self.expires_at_ms.is_none_or(|exp| now_ms() < exp)
    }
}

#[derive(Clone, PartialEq, Eq, Debug, Default)]
pub(crate) struct ComponentRuntimeState {
    pub(crate) component_id: Option<String>,
    pub(crate) received: HashMap<String, ReceivedSignalEntry>,
    pub(crate) emitted: HashSet<String>,
    pub(crate) public_emitted: HashMap<String, SignalTransaction>,
    pub(crate) public_received: HashMap<String, SignalTransaction>,
    pub(crate) checked: bool,
    pub(crate) loading: bool,
    pub(crate) last_success: bool,
    pub(crate) last_error: bool,
    pub(crate) async_gen: u64,
}

#[derive(Copy, Clone, PartialEq)]
pub struct ShorthandHandle {
    pub(crate) instance_id: ComponentInstanceId,
    pub(crate) file: &'static str,
    pub(crate) state: Signal<ComponentRuntimeState>,
}

impl ShorthandHandle {
    /// Returns this mounted component's unique runtime instance ID.
    pub fn instance_id(&self) -> ComponentInstanceId {
        self.instance_id
    }

    /// Returns the declared component ID associated with this handle, if any.
    pub fn component_id(&self) -> Option<String> {
        self.state.read().component_id.clone()
    }
}

/// Unified shorthand context prop accepting a string key, a [`ShorthandHandle`], or nothing.
#[derive(Clone, PartialEq, Default)]
pub enum ShorthandCtx {
    #[default]
    None,
    Key(String),
    Handle(ShorthandHandle),
}

impl ShorthandCtx {
    /// Returns the declared component/persistence key if one was provided.
    pub fn key(&self) -> Option<String> {
        match self {
            Self::None => None,
            Self::Key(key) => Some(key.clone()),
            Self::Handle(handle) => handle.component_id(),
        }
    }

    /// Returns the explicit [`ShorthandHandle`] if one was provided.
    pub fn handle(&self) -> Option<ShorthandHandle> {
        match self {
            Self::Handle(handle) => Some(*handle),
            _ => None,
        }
    }
}

impl From<&str> for ShorthandCtx {
    fn from(value: &str) -> Self {
        Self::Key(value.to_string())
    }
}

impl From<String> for ShorthandCtx {
    fn from(value: String) -> Self {
        Self::Key(value)
    }
}

impl From<ShorthandHandle> for ShorthandCtx {
    fn from(value: ShorthandHandle) -> Self {
        Self::Handle(value)
    }
}

impl From<Option<ShorthandHandle>> for ShorthandCtx {
    fn from(value: Option<ShorthandHandle>) -> Self {
        match value {
            Some(handle) => Self::Handle(handle),
            None => Self::None,
        }
    }
}

impl From<Option<String>> for ShorthandCtx {
    fn from(value: Option<String>) -> Self {
        match value {
            Some(key) => Self::Key(key),
            None => Self::None,
        }
    }
}

/// Resolves a [`ShorthandCtx`] into a [`ShorthandHandle`], registering a fallback instance if needed.
#[track_caller]
pub fn use_shorthand_ctx(ctx: &ShorthandCtx) -> ShorthandHandle {
    let fallback_id = if ctx.handle().is_some() {
        None
    } else {
        ctx.key()
    };
    let fallback = use_shorthand(fallback_id);
    ctx.handle().unwrap_or(fallback)
}

struct RegisteredComponent {
    component_id: Option<String>,
    instance_id: ComponentInstanceId,
    file: &'static str,
    attrs: Vec<(String, String)>,
    subscriptions: HashMap<String, Callback<SignalPayload>>,
    bindings: HashMap<String, PropertyBinding>,
    state: Signal<ComponentRuntimeState>,
}

static NEXT_ID: AtomicU64 = AtomicU64::new(1);
static NEXT_REVISION: AtomicU64 = AtomicU64::new(1);

thread_local! {
    static BUS: RefCell<HashMap<ComponentInstanceId, RegisteredComponent>> = RefCell::new(HashMap::new());
}

fn now_ms() -> u128 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis())
        .unwrap_or(0)
}

#[track_caller]
pub fn use_shorthand(component_id: impl Into<Option<String>>) -> ShorthandHandle {
    let caller_file = std::panic::Location::caller().file();
    let id = use_hook(|| ComponentInstanceId(NEXT_ID.fetch_add(1, Ordering::Relaxed)));
    let comp_id = component_id.into();
    let comp_id_for_state = comp_id.clone();
    let mut state = use_signal(|| ComponentRuntimeState {
        component_id: comp_id_for_state,
        ..Default::default()
    });

    BUS.with(|bus| {
        let mut map = bus.borrow_mut();
        map.entry(id)
            .and_modify(|entry| {
                entry.component_id = comp_id.clone();
                entry.state = state;
            })
            .or_insert_with(|| RegisteredComponent {
                component_id: comp_id,
                instance_id: id,
                file: caller_file,
                attrs: Vec::new(),
                subscriptions: HashMap::new(),
                bindings: HashMap::new(),
                state,
            });
    });

    // Clear OneShot received signals from both internal and public views after render.
    use_effect(move || {
        let one_shots: Vec<String> = state
            .read()
            .received
            .iter()
            .filter(|(_, entry)| matches!(entry.kind, SignalKind::OneShot))
            .map(|(name, _)| name.clone())
            .collect();

        if !one_shots.is_empty() {
            let mut runtime = state.write();
            for name in one_shots {
                runtime.received.remove(&name);
                runtime.public_received.remove(&name);
            }
        }
    });

    use_drop(move || {
        BUS.with(|bus| {
            bus.borrow_mut().remove(&id);
        });
    });

    ShorthandHandle {
        instance_id: id,
        file: caller_file,
        state,
    }
}

fn attr_value_to_string(value: &AttributeValue) -> Option<String> {
    match value {
        AttributeValue::Text(value) => Some(value.clone()),
        AttributeValue::Int(value) => Some(value.to_string()),
        AttributeValue::Float(value) => Some(value.to_string()),
        AttributeValue::Bool(value) => Some(value.to_string()),
        _ => None,
    }
}

fn scope_matches(scope: &SignalScope, target: &RegisteredComponent) -> bool {
    match scope {
        SignalScope::Global => true,
        SignalScope::Component(id) => target.component_id.as_deref() == Some(id.as_str()),
        SignalScope::File(path) => target.file == path,
        SignalScope::Dir(prefix) => target.file.starts_with(prefix),
        SignalScope::HasAttribute { key, value } => {
            target.attrs.iter().any(|(attribute, actual)| {
                attribute == key && value.as_ref().is_none_or(|expected| expected == actual)
            })
        }
        SignalScope::All(scopes) => scopes.iter().all(|scope| scope_matches(scope, target)),
        SignalScope::Any(scopes) => scopes.iter().any(|scope| scope_matches(scope, target)),
    }
}

#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub enum TriggerEvent<'a> {
    Click,
    Hover,
    Focus,
    Toggle(bool),
    Change,
    Open,
    Close,
    SignalReceived(&'a str),
}

pub(crate) fn condition_matches(
    condition: &EmissionCondition,
    event: TriggerEvent<'_>,
    state: &ComponentRuntimeState,
) -> bool {
    match condition {
        EmissionCondition::OnClick => matches!(event, TriggerEvent::Click),
        EmissionCondition::OnHover => matches!(event, TriggerEvent::Hover),
        EmissionCondition::OnFocus => matches!(event, TriggerEvent::Focus),
        EmissionCondition::OnSelfSignalReceived(name) => {
            matches!(event, TriggerEvent::SignalReceived(received) if received == name)
                || state
                    .received
                    .get(name)
                    .is_some_and(ReceivedSignalEntry::is_active)
        }
        EmissionCondition::OnToggle => matches!(event, TriggerEvent::Toggle(_)),
        EmissionCondition::OnChecked => matches!(event, TriggerEvent::Toggle(true)),
        EmissionCondition::OnUnchecked => matches!(event, TriggerEvent::Toggle(false)),
        EmissionCondition::OnChange => matches!(event, TriggerEvent::Change),
        EmissionCondition::OnOpen => matches!(event, TriggerEvent::Open | TriggerEvent::Toggle(true)),
        EmissionCondition::OnClose => matches!(event, TriggerEvent::Close | TriggerEvent::Toggle(false)),
        EmissionCondition::Any(conditions) => conditions
            .iter()
            .any(|condition| condition_matches(condition, event, state)),
        EmissionCondition::All(conditions) => conditions
            .iter()
            .all(|condition| condition_matches(condition, event, state)),
    }
}

impl ShorthandHandle {
    pub fn sync_meta(&self, attributes: &[Attribute], subscriptions: &[SignalSubscription]) {
        let attrs = attributes
            .iter()
            .filter_map(|attribute| {
                attr_value_to_string(&attribute.value)
                    .map(|value| (attribute.name.to_string(), value))
            })
            .collect();

        let subscriptions = subscriptions
            .iter()
            .map(|subscription| (subscription.name.clone(), subscription.handler))
            .collect();

        BUS.with(|bus| {
            if let Some(entry) = bus.borrow_mut().get_mut(&self.instance_id) {
                entry.attrs = attrs;
                entry.subscriptions = subscriptions;
            }
        });
    }

    /// Registers property setters that can be invoked by incoming signals.
    ///
    /// The key is the signal name. The binding's property identifies the
    /// component property being updated.
    pub fn sync_bindings(&self, bindings: &[PropertyBinding]) {
        let bindings = bindings
            .iter()
            .map(|binding| (binding.signal_name.clone(), binding.clone()))
            .collect();

        BUS.with(|bus| {
            if let Some(entry) = bus.borrow_mut().get_mut(&self.instance_id) {
                entry.bindings = bindings;
            }
        });
    }

    /// Emits signals matching the supplied event.
    pub fn emit_for(&mut self, event: TriggerEvent<'_>, signals: &[EmitSignal]) {
        let inherent_value = match event {
            TriggerEvent::Toggle(value) => Some(SignalPayload::Bool(value)),
            _ => None,
        };

        self.emit_for_resolved(event, signals, inherent_value.as_ref());
    }

    /// Emits signals matching the event, resolving inherent component values.
    pub fn emit_for_with_value(
        &mut self,
        event: TriggerEvent<'_>,
        signals: &[EmitSignal],
        inherent_value: SignalPayload,
    ) {
        self.emit_for_resolved(event, signals, Some(&inherent_value));
    }

    fn emit_for_resolved(
        &mut self,
        event: TriggerEvent<'_>,
        signals: &[EmitSignal],
        inherent_value: Option<&SignalPayload>,
    ) {
        let snapshot = self.state.read().clone();

        for signal in signals {
            if !condition_matches(&signal.emission_condition, event, &snapshot) {
                continue;
            }

            let payload = match &signal.payload {
                SignalPayload::InherentComponentValue => {
                    let Some(value) = inherent_value else {
                        tracing::warn!(
                            "Signal `{}` requested InherentComponentValue, but the emitting component did not provide one",
                            signal.name
                        );
                        continue;
                    };

                    value.clone()
                }
                payload => payload.clone(),
            };

            self.emit_resolved(signal, payload);
        }
    }

    /// Emits a signal with its configured payload.
    pub fn emit(&mut self, signal: &EmitSignal) {
        if matches!(signal.payload, SignalPayload::InherentComponentValue) {
            tracing::warn!(
                "Signal `{}` requested InherentComponentValue through emit(); use emit_for_with_value() instead",
                signal.name
            );
            return;
        }

        self.emit_resolved(signal, signal.payload.clone());
    }

    fn emit_resolved(&mut self, signal: &EmitSignal, payload: SignalPayload) {
        let revision = NEXT_REVISION.fetch_add(1, Ordering::Relaxed);

        self.state.write().emitted.insert(signal.name.clone());

        let sender_id = self.instance_id;
        let sender_component_id = BUS.with(|bus| {
            bus.borrow()
                .get(&sender_id)
                .and_then(|entry| entry.component_id.clone())
        });

        if signal.public_emission {
            self.state.write().public_emitted.insert(
                signal.name.clone(),
                SignalTransaction {
                    signal_name: signal.name.clone(),
                    payload: payload.clone(),
                    revision,
                    component_id: sender_component_id,
                    instance_id: sender_id,
                },
            );
        }

        let deliveries: Vec<(
            ComponentInstanceId,
            Signal<ComponentRuntimeState>,
            Option<Callback<SignalPayload>>,
            Option<PropertyBinding>,
            Option<String>,
        )> = BUS.with(|bus| {
            let map = bus.borrow();
            let mut targets = Vec::new();

            for (instance_id, entry) in map.iter() {
                if (!signal.allow_self_delivery && *instance_id == sender_id)
                    || !scope_matches(&signal.scope, entry)
                {
                    continue;
                }

                let handler = entry.subscriptions.get(&signal.name).copied();
                let binding = entry.bindings.get(&signal.name).cloned();

                if handler.is_some() || binding.is_some() {
                    targets.push((
                        *instance_id,
                        entry.state,
                        handler,
                        binding,
                        entry.component_id.clone(),
                    ));
                } else if let SignalScope::Component(target_id) = &signal.scope {
                    if entry.component_id.as_deref() == Some(target_id.as_str()) {
                        tracing::warn!(
                            "Signal `{}` targeted component `{target_id}`, which has no `on_signal_received` handler for it",
                            signal.name
                        );
                    }
                }
            }

            targets
        });

        let expires_at_ms = match signal.kind {
            SignalKind::Timed(ttl) => Some(now_ms() + ttl.as_millis()),
            _ => None,
        };

        for (instance_id, mut target_state, handler, binding, component_id) in deliveries {
            target_state.write().received.insert(
                signal.name.clone(),
                ReceivedSignalEntry {
                    payload: payload.clone(),
                    kind: signal.kind,
                    mut_permission: signal.mut_permission,
                    expires_at_ms,
                    revision,
                },
            );

            if signal.public_receiving {
                target_state.write().public_received.insert(
                    signal.name.clone(),
                    SignalTransaction {
                        signal_name: signal.name.clone(),
                        payload: payload.clone(),
                        revision,
                        component_id,
                        instance_id,
                    },
                );
            }

            if let Some(binding) = binding {
                binding.setter.call(payload.clone());
            }

            if let Some(handler) = handler {
                handler.call(payload.clone());
            }
        }
    }

    pub fn try_mutate_received(
        &mut self,
        name: &str,
        new_payload: SignalPayload,
    ) -> Result<(), &'static str> {
        let mut state = self.state.write();

        let Some(entry) = state.received.get_mut(name) else {
            return Err("signal not received by this component");
        };

        if !entry.mut_permission {
            tracing::warn!("Blocked mutation of signal `{name}`: mut_permission is false");
            return Err("mut_permission is false");
        }

        entry.payload = new_payload;
        entry.revision = NEXT_REVISION.fetch_add(1, Ordering::Relaxed);
        Ok(())
    }

    /// Starts an asynchronous operation and returns its generation.
    pub fn begin_async(&mut self) -> u64 {
        let mut state = self.state.write();
        state.async_gen = state.async_gen.wrapping_add(1);
        state.loading = true;
        state.async_gen
    }

    /// Finishes successfully only if this is still the latest operation.
    pub fn finish_async_ok(&mut self, generation: u64) -> bool {
        let mut state = self.state.write();

        if state.async_gen != generation {
            return false;
        }

        state.loading = false;
        state.last_success = true;
        state.last_error = false;
        true
    }

    /// Finishes with an error only if this is still the latest operation.
    pub fn finish_async_err(&mut self, generation: u64) -> bool {
        let mut state = self.state.write();

        if state.async_gen != generation {
            return false;
        }

        state.loading = false;
        state.last_success = false;
        state.last_error = true;
        true
    }

    // Retained for compatibility with existing callers.
    pub fn set_loading(&mut self, loading: bool) {
        self.state.write().loading = loading;
    }

    // Retained for compatibility with existing callers.
    pub fn mark_success(&mut self) {
        let mut state = self.state.write();
        state.loading = false;
        state.last_success = true;
        state.last_error = false;
    }

    // Retained for compatibility with existing callers.
    pub fn mark_error(&mut self) {
        let mut state = self.state.write();
        state.loading = false;
        state.last_success = false;
        state.last_error = true;
    }

    pub fn set_checked(&mut self, checked: bool) {
        self.state.write().checked = checked;
    }
}

/// Returns whether this component has an active received signal.
pub fn self_received_signal(handle: ShorthandHandle, signal_name: &str, expected: bool) -> bool {
    let received = handle
        .state
        .read()
        .received
        .get(signal_name)
        .is_some_and(ReceivedSignalEntry::is_active);

    received == expected
}

/// Returns the latest received payload for this component.
///
/// Reading the runtime signal makes this query reactive in Dioxus.
pub fn self_received_signal_payload(
    handle: ShorthandHandle,
    signal_name: &str,
) -> Option<SignalPayload> {
    handle
        .state
        .read()
        .received
        .get(signal_name)
        .filter(|entry| entry.is_active())
        .map(|entry| entry.payload.clone())
}

/// Returns whether the latest received payload equals the expected payload.
pub fn self_received_signal_is(
    handle: ShorthandHandle,
    signal_name: &str,
    expected: &SignalPayload,
) -> bool {
    self_received_signal_payload(handle, signal_name).is_some_and(|payload| payload == *expected)
}

/// Returns whether this component has emitted a signal with this name.
pub fn self_emitted_signal(handle: ShorthandHandle, signal_name: &str, expected: bool) -> bool {
    let emitted = handle.state.read().emitted.contains(signal_name);
    emitted == expected
}

/// Returns all mounted runtime instance IDs matching a declared component ID.
pub fn registered_instances(component_id: &str) -> Vec<ComponentInstanceId> {
    BUS.with(|bus| {
        bus.borrow()
            .values()
            .filter(|entry| entry.component_id.as_deref() == Some(component_id))
            .map(|entry| entry.instance_id)
            .collect()
    })
}

/// Returns the reactive runtime state for a specific mounted instance.
#[allow(dead_code)]
pub(crate) fn instance_state(instance_id: ComponentInstanceId) -> Option<Signal<ComponentRuntimeState>> {
    BUS.with(|bus| bus.borrow().get(&instance_id).map(|entry| entry.state))
}

/// Returns the reactive runtime state for a declared component ID iff exactly one instance is mounted.
pub(crate) fn single_instance_state(
    component_id: &str,
) -> Result<Signal<ComponentRuntimeState>, LookupError> {
    let matches: Vec<Signal<ComponentRuntimeState>> = BUS.with(|bus| {
        bus.borrow()
            .values()
            .filter(|entry| entry.component_id.as_deref() == Some(component_id))
            .map(|entry| entry.state)
            .collect()
    });

    match matches.len() {
        0 => Err(LookupError::NotFound),
        1 => Ok(matches[0]),
        count => Err(LookupError::Ambiguous(count)),
    }
}

fn has_active_public_received(runtime: &ComponentRuntimeState, signal_name: &str) -> bool {
    runtime.public_received.contains_key(signal_name)
        && runtime
            .received
            .get(signal_name)
            .is_some_and(ReceivedSignalEntry::is_active)
}

/// Checks whether a uniquely mounted component has publicly received an active signal.
pub fn component_received_signal(
    component_id: &str,
    signal_name: &str,
    expected: bool,
) -> Result<bool, LookupError> {
    let state = single_instance_state(component_id)?;
    let received = has_active_public_received(&state.read(), signal_name);
    Ok(received == expected)
}

/// Gets a uniquely mounted component's latest active publicly received payload.
pub fn component_received_signal_payload(
    component_id: &str,
    signal_name: &str,
) -> Option<SignalPayload> {
    let state = single_instance_state(component_id).ok()?;
    let runtime = state.read();
    if !has_active_public_received(&runtime, signal_name) {
        return None;
    }
    runtime
        .public_received
        .get(signal_name)
        .map(|transaction| transaction.payload.clone())
}

/// Checks whether a uniquely mounted component has publicly emitted a signal.
pub fn component_emitted_signal(
    component_id: &str,
    signal_name: &str,
    expected: bool,
) -> Result<bool, LookupError> {
    let state = single_instance_state(component_id)?;
    let emitted = state.read().public_emitted.contains_key(signal_name);
    Ok(emitted == expected)
}

/// Gets a uniquely mounted component's latest publicly emitted payload.
pub fn component_emitted_signal_payload(
    component_id: &str,
    signal_name: &str,
) -> Option<SignalPayload> {
    let state = single_instance_state(component_id).ok()?;
    let runtime = state.read();
    runtime
        .public_emitted
        .get(signal_name)
        .map(|transaction| transaction.payload.clone())
}

/// Gets a uniquely mounted component's latest public emission transaction.
pub fn component_emitted_transaction(
    component_id: &str,
    signal_name: &str,
) -> Option<SignalTransaction> {
    let state = single_instance_state(component_id).ok()?;
    let runtime = state.read();
    runtime.public_emitted.get(signal_name).cloned()
}

/// Gets a uniquely mounted component's latest active public reception transaction.
pub fn component_received_transaction(
    component_id: &str,
    signal_name: &str,
) -> Option<SignalTransaction> {
    let state = single_instance_state(component_id).ok()?;
    let runtime = state.read();
    if !has_active_public_received(&runtime, signal_name) {
        return None;
    }
    runtime.public_received.get(signal_name).cloned()
}

/// Resolves the effective [`ComponentState`] from an explicit override and automatic async/error state.
pub fn effective_state(
    handle: ShorthandHandle,
    explicit: Option<ComponentState>,
    auto_state: bool,
) -> ComponentState {
    match (explicit, auto_state) {
        (Some(state), false) => state,
        (Some(state), true) if !matches!(state, ComponentState::Idle) => state,
        (_, true) => {
            if handle.state.read().loading {
                ComponentState::Loading
            } else if handle.state.read().last_error {
                ComponentState::Error
            } else {
                ComponentState::Idle
            }
        }
        (None, false) => ComponentState::Idle,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn scope_and_payload_helpers_work() {
        let b = SignalPayload::Bool(true);
        assert_eq!(b.as_bool(), Some(true));
        assert_eq!(SignalPayload::String("hi".into()).as_bool(), None);

        let sig = EmitSignal::new("save", SignalScope::Component("SaveButton".into()))
            .with_kind(SignalKind::OneShot)
            .allow_mut(true)
            .allow_self_delivery(true)
            .public_transaction(true);

        assert_eq!(sig.name, "save");
        assert!(sig.mut_permission);
        assert!(sig.allow_self_delivery);
        assert!(sig.public_emission);
        assert!(sig.public_receiving);
    }

    #[test]
    fn lookup_errors_distinguish_missing_and_ambiguous() {
        assert_eq!(
            component_received_signal("NonExistentComponent", "save", false),
            Err(LookupError::NotFound)
        );
        assert_eq!(
            component_emitted_signal("NonExistentComponent", "save", false),
            Err(LookupError::NotFound)
        );
        assert!(registered_instances("NonExistentComponent").is_empty());
    }

    #[test]
    fn property_binding_validates_bool_payload() {
        thread_local! {
            static CALLED: std::cell::Cell<Option<bool>> = const { std::cell::Cell::new(None) };
        }

        fn app() -> Element {
            let binding = PropertyBinding::bind_bool(
                "toggle_sig",
                "checked",
                Callback::new(|val| {
                    CALLED.with(|c| c.set(Some(val)));
                }),
            );
            binding.setter.call(SignalPayload::String("wrong".into()));
            assert_eq!(CALLED.with(|c| c.get()), None);
            binding.setter.call(SignalPayload::Bool(true));
            rsx! { div {} }
        }

        CALLED.with(|c| c.set(None));
        let mut dom = VirtualDom::new(app);
        dom.rebuild_in_place();
        assert_eq!(CALLED.with(|c| c.get()), Some(true));
    }

    #[test]
    fn multi_instance_registration_and_cleanup() {
        #[component]
        fn TwoSwitches() -> Element {
            let h1 = use_shorthand("DupSwitch".to_string());
            let h2 = use_shorthand("DupSwitch".to_string());
            assert_ne!(h1.instance_id(), h2.instance_id());
            assert_eq!(registered_instances("DupSwitch").len(), 2);
            assert_eq!(
                single_instance_state("DupSwitch").err(),
                Some(LookupError::Ambiguous(2))
            );
            rsx! { div {} }
        }

        let mut dom = VirtualDom::new(TwoSwitches);
        dom.rebuild_in_place();
        drop(dom);
        assert!(registered_instances("DupSwitch").is_empty());
    }
}
