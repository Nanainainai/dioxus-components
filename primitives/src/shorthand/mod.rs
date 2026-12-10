#![allow(missing_docs)]

pub mod action;
pub mod attribute;
pub mod route;
pub mod signal;
pub mod state;

pub use action::{AsyncAction, AsyncOptionStringAction, AsyncStringAction, AsyncToggleAction};
pub use attribute::{AttributePath, AttributePathError, AttributeSegment, AttributeTarget};
pub use route::RouteAction;
pub use signal::{
    component_emitted_signal, component_emitted_signal_payload, component_emitted_transaction,
    component_received_signal, component_received_signal_payload, component_received_transaction, effective_state,
    registered_instances, self_emitted_signal, self_received_signal,
    self_received_signal_is, self_received_signal_payload, use_shorthand, use_shorthand_ctx,
    ComponentInstanceId, EmissionCondition, EmitSignal, LookupError, PropertyBinding,
    ShorthandCtx, ShorthandHandle, SignalKind, SignalPayload, SignalScope, SignalSubscription, SignalTransaction,
    TriggerEvent,
};
pub use state::{use_scoped_state, ComponentState, SaveStateScope};
