//! Defines the [`Toggle`] component for creating toggle buttons.

use crate::condition::{is_loading, on_error as on_error_state};
use crate::shorthand::{use_scoped_state, use_shorthand, use_shorthand_ctx, AsyncToggleAction, ComponentState, EmitSignal, SaveStateScope, PropertyBinding, ShorthandCtx, SignalSubscription, TriggerEvent};
use crate::use_controlled;
use dioxus::prelude::*;
use std::rc::Rc;

/// The props for the [`Toggle`] component.
#[derive(Props, Clone, PartialEq)]
pub struct ToggleProps {
    /// The controlled pressed state of the toggle.
    pub pressed: ReadSignal<Option<bool>>,

    /// The default pressed state when uncontrolled.
    #[props(default)]
    pub default_pressed: bool,

    /// Whether the toggle is disabled.
    #[props(default)]
    pub disabled: ReadSignal<bool>,

    /// Callback fired when the pressed state changes.
    #[props(default)]
    pub on_pressed_change: Callback<bool>,

    /// Handle from `use_shorthand(id)` for isolated condition checks.
    #[props(into, default)]
    pub ctx: ShorthandCtx,

    /// Custom or override component state.
    #[props(default)]
    pub state: Option<ComponentState>,

    /// Automatically sets Loading and Error during or after `on_async`.
    #[props(default = true)]
    pub auto_state: bool,

    /// Persistence scope for uncontrolled pressed state.
    #[props(default)]
    pub save_state_scope: SaveStateScope,

    /// Scoped signals emitted by this toggle.
    #[props(default)]
    pub emit_signal: Vec<EmitSignal>,

    /// Named signal subscriptions accepted by this toggle.
    #[props(default)]
    pub on_signal_received: Vec<SignalSubscription>,

    /// Optional signal name bound to this toggle's `pressed` property.
    #[props(default)]
    pub bind_pressed: Option<String>,

    /// Explicit property bindings invoked by incoming signals.
    #[props(default)]
    pub property_bindings: Vec<PropertyBinding>,

    /// Async action receiving the target pressed state.
    #[props(default)]
    pub on_async: Option<AsyncToggleAction>,

    /// Whether to flip pressed immediately and roll back on failure.
    #[props(default = true)]
    pub optimistic: bool,

    /// Callback invoked when `on_async` returns successfully.
    #[props(default)]
    pub on_success: Option<EventHandler<()>>,

    /// Callback invoked when `on_async` returns an error.
    #[props(default)]
    pub on_error: Option<EventHandler<String>>,

    // https://github.com/DioxusLabs/dioxus/issues/2467
    /// Callback fired when the toggle is mounted.
    #[props(default)]
    pub onmounted: Callback<Event<MountedData>>,

    /// Callback fired when the toggle receives focus.
    #[props(default)]
    pub onfocus: Callback<Event<FocusData>>,

    /// Callback fired when a key is pressed on the toggle.
    #[props(default)]
    pub onkeydown: Callback<Event<KeyboardData>>,

    /// Additional attributes to apply to the toggle element.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,

    /// The children of the toggle component.
    pub children: Element,
}

/// # Toggle
///
/// A button that can be toggled on or off.
///
/// Supports controlled and uncontrolled state, persistence, shorthand
/// interactions, and optional asynchronous actions.
///
/// ## Styling
///
/// The [`Toggle`] component defines the following data attributes:
/// - `data-state`: Indicates the pressed state (`on` or `off`).
/// - `data-status`: Indicates the component status.
/// - `data-disabled`: Indicates whether the toggle is disabled.
/// - `data-loading`: Indicates whether an asynchronous action is running.
/// - `data-error`: Indicates whether the shorthand context has an error.
#[component]
pub fn Toggle(props: ToggleProps) -> Element {
    let mut handle = use_shorthand_ctx(&props.ctx);

    let mut persisted =
        use_scoped_state(&props.save_state_scope, props.ctx.key().as_deref(), || {
            props.default_pressed
        });

    let (pressed, set_pressed) =
        use_controlled(props.pressed, *persisted.read(), props.on_pressed_change);

    let current_pressed = pressed();

    handle.set_checked(current_pressed);
    handle.sync_meta(&props.attributes, &props.on_signal_received);

    let mut bindings = props.property_bindings.clone();
    if let Some(signal_name) = &props.bind_pressed {
        bindings.push(PropertyBinding::bind_bool(
            signal_name.clone(),
            "pressed",
            Callback::new(move |val| {
                persisted.set(val);
                set_pressed.call(val);
            }),
        ));
    }
    handle.sync_bindings(&bindings);

    let effective_state = match (props.state, props.auto_state) {
        (Some(explicit), false) => explicit,
        (Some(explicit), true) if !matches!(explicit, ComponentState::Idle) => explicit,
        (_, true) => {
            if is_loading(handle) {
                ComponentState::Loading
            } else if on_error_state(handle) {
                ComponentState::Error
            } else {
                ComponentState::Idle
            }
        }
        (None, false) => ComponentState::Idle,
    };

    let loading = effective_state.is_loading();
    let has_error = effective_state.is_error();
    let is_disabled = (props.disabled)() || effective_state.is_disabled();

    // Safari and Firefox on macOS do not focus <button> on click by default.
    // Capture a mounted ref so we can explicitly focus on click.
    let mut button_ref: Signal<Option<Rc<MountedData>>> = use_signal(|| None);

    let user_onmounted = props.onmounted;
    let user_onfocus = props.onfocus;
    let user_onkeydown = props.onkeydown;

    let emit_click = props.emit_signal.clone();
    let emit_hover = props.emit_signal.clone();
    let emit_focus = props.emit_signal.clone();

    let on_async = props.on_async.clone();
    let optimistic = props.optimistic;
    let on_success = props.on_success;
    let on_error = props.on_error;

    rsx! {
        button {
            onmounted: move |evt: Event<MountedData>| {
                button_ref.set(Some(evt.data()));
                user_onmounted.call(evt);
            },

            onfocus: move |evt: Event<FocusData>| {
                if !is_disabled {
                    handle.emit_for(TriggerEvent::Focus, &emit_focus);
                }

                user_onfocus.call(evt);
            },

            onmouseenter: move |_| {
                if !is_disabled {
                    handle.emit_for(TriggerEvent::Hover, &emit_hover);
                }
            },

            onkeydown: move |evt: Event<KeyboardData>| {
                user_onkeydown.call(evt);
            },

            type: "button",
            disabled: is_disabled,
            aria_pressed: current_pressed,
            aria_busy: if loading { Some("true") } else { None },
            aria_invalid: if has_error { Some("true") } else { None },

            "data-state": if current_pressed { "on" } else { "off" },
            "data-status": effective_state.as_str(),
            "data-disabled": is_disabled,
            "data-loading": if loading { Some("true") } else { None },
            "data-error": if has_error { Some("true") } else { None },

            onclick: move |_| {
                if is_disabled {
                    return;
                }

                let prev_pressed = pressed();
                let new_pressed = !prev_pressed;

                handle.emit_for(TriggerEvent::Click, &emit_click);

                if let Some(action) = on_async.clone() {
                    let gen = handle.begin_async();

                    if optimistic {
                        persisted.set(new_pressed);
                        set_pressed.call(new_pressed);

                        handle.emit_for(
                            TriggerEvent::Toggle(new_pressed),
                            &emit_click,
                        );
                    }

                    let fut = action.call(new_pressed);

                    let mut task_handle = handle;
                    let mut task_persisted = persisted;
                    let task_set_pressed = set_pressed;
                    let task_emit = emit_click.clone();

                    spawn(async move {
                        match fut.await {
                            Ok(()) => {
                                if task_handle.finish_async_ok(gen) {
                                    if !optimistic {
                                        task_persisted.set(new_pressed);
                                        task_set_pressed.call(new_pressed);

                                        task_handle.emit_for(
                                            TriggerEvent::Toggle(new_pressed),
                                            &task_emit,
                                        );
                                    }

                                    if let Some(callback) = on_success {
                                        callback.call(());
                                    }
                                }
                            }

                            Err(err) => {
                                if task_handle.finish_async_err(gen) {
                                    if optimistic {
                                        task_persisted.set(prev_pressed);
                                        task_set_pressed.call(prev_pressed);
                                    }

                                    if let Some(callback) = on_error {
                                        callback.call(err);
                                    }
                                }
                            }
                        }
                    });
                } else {
                    persisted.set(new_pressed);
                    set_pressed.call(new_pressed);

                    handle.emit_for(
                        TriggerEvent::Toggle(new_pressed),
                        &emit_click,
                    );
                }

                if let Some(node) = button_ref() {
                    spawn(async move {
                        let _ = node.set_focus(true).await;
                    });
                }
            },

            ..props.attributes,
            {props.children}
        }
    }
}
