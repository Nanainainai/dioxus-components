//! Defines the [`Checkbox`] component and its subcomponents, which manage checkbox inputs with controlled state.

use crate::condition::{is_loading, on_error as on_error_state};
use crate::shorthand::{use_scoped_state, use_shorthand_ctx, AsyncToggleAction, ComponentState, EmitSignal, SaveStateScope, PropertyBinding, ShorthandCtx, SignalSubscription, TriggerEvent};
use crate::{use_controlled, use_unique_id};
use dioxus_core::{document::eval, prelude::*};
use std::ops::Not;
use std::rc::Rc;

/// The state of a [`Checkbox`] component.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum CheckboxState {
    /// The checkbox is checked.
    Checked,
    /// The checkbox is in an indeterminate state, meaning it is neither checked nor unchecked.
    Indeterminate,
    /// The checkbox is unchecked.
    Unchecked,
}

impl CheckboxState {
    fn to_aria_checked(self) -> &'static str {
        match self {
            CheckboxState::Checked => "true",
            CheckboxState::Indeterminate => "mixed",
            CheckboxState::Unchecked => "false",
        }
    }

    fn to_data_state(self) -> &'static str {
        match self {
            CheckboxState::Checked => "checked",
            CheckboxState::Indeterminate => "indeterminate",
            CheckboxState::Unchecked => "unchecked",
        }
    }
}

impl From<CheckboxState> for bool {
    fn from(value: CheckboxState) -> Self {
        !matches!(value, CheckboxState::Unchecked)
    }
}

impl Not for CheckboxState {
    type Output = Self;

    fn not(self) -> Self::Output {
        match self {
            Self::Unchecked => Self::Checked,
            _ => Self::Unchecked,
        }
    }
}

#[derive(Clone, Copy)]
struct CheckboxCtx {
    checked: Memo<CheckboxState>,
    disabled: ReadSignal<bool>,
}

/// The props for the [`Checkbox`] component.
#[derive(Props, Clone, PartialEq)]
pub struct CheckboxProps {
    /// The controlled state of the checkbox.
    pub checked: ReadSignal<Option<CheckboxState>>,

    /// The default state of the checkbox when it is not controlled.
    #[props(default = CheckboxState::Unchecked)]
    pub default_checked: CheckboxState,

    /// Whether the checkbox is required in a form.
    #[props(default)]
    pub required: ReadSignal<bool>,

    /// Whether the checkbox is disabled.
    #[props(default)]
    pub disabled: ReadSignal<bool>,

    /// The name of the checkbox, used in forms.
    #[props(default)]
    pub name: ReadSignal<String>,

    /// The value of the checkbox, which can be used in forms.
    #[props(default = ReadSignal::new(Signal::new(String::from("on"))))]
    pub value: ReadSignal<String>,

    /// Callback that is called when the checked state changes.
    #[props(default)]
    pub on_checked_change: Callback<CheckboxState>,

    /// Optional shorthand context handle.
    #[props(into, default)]
    pub ctx: ShorthandCtx,

    /// Explicit component state override.
    #[props(default)]
    pub state: Option<ComponentState>,

    /// Whether automatic loading and error states are enabled.
    #[props(default = true)]
    pub auto_state: bool,

    /// Scope used to persist the checkbox state.
    #[props(default)]
    pub save_state_scope: SaveStateScope,

    /// Signals emitted by checkbox interactions.
    #[props(default)]
    pub emit_signal: Vec<EmitSignal>,

    /// Signal subscriptions received by this checkbox.
    #[props(default)]
    pub on_signal_received: Vec<SignalSubscription>,

    /// Optional signal name bound to this checkbox's `checked` property.
    #[props(default)]
    pub bind_checked: Option<String>,

    /// Explicit property bindings invoked by incoming signals.
    #[props(default)]
    pub property_bindings: Vec<PropertyBinding>,

    /// Optional asynchronous action executed when toggling.
    #[props(default)]
    pub on_async: Option<AsyncToggleAction>,

    /// Whether to update the state before the asynchronous action completes.
    #[props(default = true)]
    pub optimistic: bool,

    /// Callback fired when the asynchronous action succeeds.
    #[props(default)]
    pub on_success: Option<EventHandler<()>>,

    /// Callback fired when the asynchronous action fails.
    #[props(default)]
    pub on_error: Option<EventHandler<String>>,

    /// Additional attributes to apply to the checkbox element.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,

    /// The children to render inside the checkbox.
    pub children: Element,
}

/// # Checkbox
///
/// A checkbox input supporting controlled and uncontrolled state,
/// persistence, shorthand interactions, and optional asynchronous actions.
///
/// ## Styling
///
/// The [`Checkbox`] component defines the following data attributes:
/// - `data-state`: `checked`, `indeterminate`, or `unchecked`.
/// - `data-status`: The component status.
/// - `data-disabled`: Indicates whether the checkbox is disabled.
/// - `data-loading`: Indicates whether an asynchronous action is running.
/// - `data-error`: Indicates whether the shorthand context has an error.
#[component]
pub fn Checkbox(props: CheckboxProps) -> Element {
    let mut handle = use_shorthand_ctx(&props.ctx);

    let mut persisted =
        use_scoped_state(&props.save_state_scope, props.ctx.key().as_deref(), || {
            props.default_checked
        });

    let (checked, set_checked) =
        use_controlled(props.checked, *persisted.read(), props.on_checked_change);

    let current_checked = checked();

    handle.set_checked(bool::from(current_checked));
    handle.sync_meta(&props.attributes, &props.on_signal_received);

    let mut bindings = props.property_bindings.clone();
    if let Some(signal_name) = &props.bind_checked {
        bindings.push(PropertyBinding::bind_bool(
            signal_name.clone(),
            "checked",
            Callback::new(move |val| {
                let next = if val {
                    CheckboxState::Checked
                } else {
                    CheckboxState::Unchecked
                };
                persisted.set(next);
                set_checked.call(next);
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

    // Keep the effective disabled state available to the indicator and hidden input.
    let mut disabled_sig = use_signal(|| is_disabled);
    if *disabled_sig.read() != is_disabled {
        disabled_sig.set(is_disabled);
    }

    use_context_provider(|| CheckboxCtx {
        checked,
        disabled: disabled_sig.into(),
    });

    // Safari and Firefox on macOS do not focus <button> on click by default.
    // Capture a mounted ref so we can explicitly focus on click.
    let mut button_ref: Signal<Option<Rc<MountedData>>> = use_signal(|| None);

    let emit_click = props.emit_signal.clone();
    let emit_hover = props.emit_signal.clone();
    let emit_focus = props.emit_signal.clone();

    let on_async = props.on_async.clone();
    let optimistic = props.optimistic;
    let on_success = props.on_success;
    let on_error = props.on_error;

    rsx! {
        button {
            type: "button",
            value: props.value,
            role: "checkbox",
            aria_checked: current_checked.to_aria_checked(),
            aria_required: props.required,
            aria_busy: if loading { Some("true") } else { None },
            aria_invalid: if has_error { Some("true") } else { None },
            disabled: is_disabled,

            "data-state": current_checked.to_data_state(),
            "data-status": effective_state.as_str(),
            "data-disabled": is_disabled,
            "data-loading": if loading { Some("true") } else { None },
            "data-error": if has_error { Some("true") } else { None },

            onmounted: move |evt| {
                button_ref.set(Some(evt.data()));
            },

            onclick: move |_| {
                if is_disabled {
                    return;
                }

                let prev_checked = checked();
                let new_checked = !prev_checked;
                let new_bool = bool::from(new_checked);

                handle.emit_for(TriggerEvent::Click, &emit_click);

                if let Some(action) = on_async.clone() {
                    let gen = handle.begin_async();

                    if optimistic {
                        persisted.set(new_checked);
                        set_checked.call(new_checked);

                        handle.emit_for(
                            TriggerEvent::Toggle(new_bool),
                            &emit_click,
                        );
                    }

                    let fut = action.call(new_bool);

                    let mut task_handle = handle;
                    let mut task_persisted = persisted;
                    let task_set_checked = set_checked;
                    let task_emit = emit_click.clone();

                    spawn(async move {
                        match fut.await {
                            Ok(()) => {
                                if task_handle.finish_async_ok(gen) {
                                    if !optimistic {
                                        task_persisted.set(new_checked);
                                        task_set_checked.call(new_checked);

                                        task_handle.emit_for(
                                            TriggerEvent::Toggle(new_bool),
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
                                        task_persisted.set(prev_checked);
                                        task_set_checked.call(prev_checked);
                                    }

                                    if let Some(callback) = on_error {
                                        callback.call(err);
                                    }
                                }
                            }
                        }
                    });
                } else {
                    persisted.set(new_checked);
                    set_checked.call(new_checked);

                    handle.emit_for(
                        TriggerEvent::Toggle(new_bool),
                        &emit_click,
                    );
                }

                if let Some(node) = button_ref() {
                    spawn(async move {
                        let _ = node.set_focus(true).await;
                    });
                }
            },

            onmouseenter: move |_| {
                if !is_disabled {
                    handle.emit_for(TriggerEvent::Hover, &emit_hover);
                }
            },

            onfocus: move |_| {
                if !is_disabled {
                    handle.emit_for(TriggerEvent::Focus, &emit_focus);
                }
            },

            // Aria says only Space can change the state of checkboxes.
            onkeydown: move |e| {
                if e.key() == Key::Named(NamedKey::Enter) {
                    e.prevent_default();
                }
            },

            ..props.attributes,
            {props.children}
        }

        BubbleInput {
            checked: checked,
            default_checked: props.default_checked,
            required: props.required,
            name: props.name,
            value: props.value,
            disabled: disabled_sig,
        }
    }
}

/// # CheckboxIndicator
///
/// The indicator for the [`Checkbox`] component, which visually represents
/// the checkbox state. The children will only be rendered when the checkbox
/// is checked or indeterminate.
///
/// This must be used inside a [`Checkbox`] component.
///
/// ## Styling
///
/// The [`CheckboxIndicator`] component defines the following data attributes:
/// - `data-state`: `checked`, `indeterminate`, or `unchecked`.
/// - `data-disabled`: Indicates whether the checkbox is disabled.
#[component]
pub fn CheckboxIndicator(
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let ctx: CheckboxCtx = use_context();
    let checked = (ctx.checked)();

    rsx! {
        span {
            "data-state": checked.to_data_state(),
            "data-disabled": ctx.disabled,
            ..attributes,

            if checked.into() {
                {children}
            }
        }
    }
}

#[component]
fn BubbleInput(
    checked: ReadSignal<CheckboxState>,
    default_checked: CheckboxState,
    #[props(extends = input)] attributes: Vec<Attribute>,
) -> Element {
    let id = use_unique_id();

    // Update the actual input state to match our virtual state.
    use_effect(move || {
        let checked = checked();

        let js = eval(
            r#"
            let id = await dioxus.recv();
            let action = await dioxus.recv();
            let input = document.getElementById(id);

            switch(action) {
                case "checked":
                    input.checked = true;
                    input.indeterminate = false;
                    break;
                case "indeterminate":
                    input.indeterminate = true;
                    input.checked = true;
                    break;
                case "unchecked":
                    input.checked = false;
                    input.indeterminate = false;
                    break;
            }
            "#,
        );

        let _ = js.send(id());
        let _ = js.send(checked.to_data_state());
    });

    rsx! {
        input {
            id,
            type: "checkbox",
            aria_hidden: "true",
            tabindex: "-1",
            position: "absolute",
            pointer_events: "none",
            opacity: "0",
            margin: "0",
            transform: "translateX(-100%)",

            // Default checked.
            checked: default_checked != CheckboxState::Unchecked,

            ..attributes,
        }
    }
}
