The button element is used to trigger actions or events in a user interface, with built-in support for async actions, automatic loading/error states, scoped signals, and routing shorthands.

## Component Structure

```rust
button {
    // Global html attributes
    class: "dx-button",
    "data-style": "outline",
    "data-size": "default",
    "data-state": "idle", // "idle" | "active" | "hover" | "focus" | "disabled" | "loading" | "error"
    // Conditional ARIA / DOM attributes when active:
    // disabled: true (when Disabled or Loading)
    // "aria-busy": "true" (when Loading)
    // "aria-invalid": "true" (when Error)
    // "aria-pressed": "true" (when Active)
    // Children
    {children}
}

```

## Shorthand Attributes

| Attribute | Type | Default | Description |
| --- | --- | --- | --- |
| `ctx` | `ShorthandCtx` | `None` | String key (`"my-id"`) or `ShorthandHandle` from `use_shorthand(id)` for persistence, bus targeting, and condition checks |
| `state` | `Option<ComponentState>` | `None` | Custom/override state (`Idle`, `Active`, `Hover`, `Focus`, `Disabled`, `Loading`, `Error`) |
| `auto_state` | `bool` | `true` | Automatically sets `Loading` and `Error` during/after `on_async` |
| `save_state_scope` | `SaveStateScope` | `Component` | Persistence scope (`Component`, `Route`, `Time(Duration)`, `Reload`) |
| `route` | `Option<RouteAction>` | `None` | `dioxus_router` shorthand (`Absolute(path)` or `Overlay(path)`) |
| `emit_signal` | `Vec<EmitSignal>` | `[]` | Scoped signals emitted on `OnClick`, `OnHover`, `OnFocus`, or `OnSelfSignalReceived` |
| `on_signal_received` | `Vec<SignalSubscription>` | `[]` | Named signal subscriptions required to receive scoped signals |
| `property_bindings` | `Vec<PropertyBinding>` | `[]` | Explicit typed property bindings invoked by incoming signals |
| `on_async` | `Option<AsyncAction>` | `None` | Async/server action with double-click protection and auto `Loading`/`Error` state |
| `on_success` | `Option<EventHandler<()>>` | `None` | Callback invoked when `on_async` returns `Ok(())` |
| `on_error` | `Option<EventHandler<String>>` | `None` | Callback invoked when `on_async` returns `Err(msg)` |

## Condition Helpers

Use `dioxus_primitives::condition` inside standard Rust `if` expressions with a `ShorthandHandle`:

* `self_received_signal(handle, name, expected)` — `true` if this component received `name` (respecting `OneShot` and `Timed`)
* `self_emitted_signal(handle, name, expected)` — `true` if this component emitted `name`
* `on_error(handle)` / `on_success(handle)` / `is_loading(handle)` — reads this component's async status

## Example

```rust
let btn = use_shorthand("save-btn".to_string());

Button {
    ctx: btn,
    variant: ButtonVariant::Primary,
    emit_signal: vec![
        EmitSignal::new("saved", SignalScope::Dir("src/pages/".to_string()))
            .with_kind(SignalKind::OneShot),
    ],
    on_async: move |_| Box::pin(async move { Ok(()) }),
    route: if self_received_signal(btn, "go_home", true) {
        RouteAction::Absolute("/".to_string())
    } else {
        RouteAction::Absolute("/dashboard".to_string())
    },
    "Save"
}

```



## Macro Registration (`#[shorthand("Id")]`)

For custom components, place `#[dioxus_primitives::shorthand_component("SaveButton")]` (or `#[dioxus_attributes::shorthand("SaveButton")]`) above `#[component]` to auto-register instances on mount and unregister on unmount. Duplicate declaration IDs across `primitives/src/` are rejected by `primitives/build.rs`.
