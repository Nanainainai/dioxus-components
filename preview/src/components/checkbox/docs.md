The Checkbox component is used to create an accessible checkbox input, with built-in support for optimistic async updates, state persistence, and scoped signals.

## Component Structure

```rust
// The checkbox component creates a checkbox button
Checkbox {
    // The checkbox indicator is a child component which will only be visible when the checkbox is checked.
    CheckboxIndicator {
        // The content of the checkbox indicator, typically an icon or image.
        {children}
    }
}

```

Rendered DOM attributes:

* `data-state`: `"checked"` | `"indeterminate"` | `"unchecked"`
* `data-status`: `"idle"` | `"disabled"` | `"loading"` | `"error"`
* `data-disabled`: `"true"` | `"false"`
* `data-loading`: `"true"` + `"aria-busy": "true"` (when loading)
* `data-error`: `"true"` + `"aria-invalid": "true"` (when error)

## Shorthand Attributes

| Attribute | Type | Default | Description |
| --- | --- | --- | --- |
| `ctx` | `ShorthandCtx` | `None` | String key (`"my-id"`) or `ShorthandHandle` from `use_shorthand(id)` for persistence, bus targeting, and condition checks |
| `state` | `Option<ComponentState>` | `None` | Custom/override state (`Idle`, `Disabled`, `Loading`, `Error`) |
| `auto_state` | `bool` | `true` | Automatically sets `Loading` and `Error` during/after `on_async` |
| `save_state_scope` | `SaveStateScope` | `Component` | Persistence scope (`Component`, `Route`, `Time(Duration)`, `Reload`) |
| `emit_signal` | `Vec<EmitSignal>` | `[]` | Scoped signals emitted on `OnToggle`, `OnChecked`, `OnUnchecked`, `OnClick`, `OnHover`, or `OnFocus` |
| `on_signal_received` | `Vec<SignalSubscription>` | `[]` | Named signal subscriptions required to receive scoped signals |
| `bind_checked` | `Option<String>` | `None` | Signal name whose `Bool` payload updates `checked` via the component setter |
| `property_bindings` | `Vec<PropertyBinding>` | `[]` | Explicit typed property bindings invoked by incoming signals |
| `on_async` | `Option<AsyncToggleAction>` | `None` | Async/server callback receiving the target `bool` state |
| `optimistic` | `bool` | `true` | Flips immediately and rolls back on `Err`; if `false`, waits for `Ok(())` |
| `on_success` | `Option<EventHandler<()>>` | `None` | Callback invoked when `on_async` returns `Ok(())` |
| `on_error` | `Option<EventHandler<String>>` | `None` | Callback invoked when `on_async` returns `Err(msg)` |

## Condition Helpers

* `is_checked(handle)` — `true` when the checkbox is `Checked` or `Indeterminate`
* `self_received_signal(handle, name, expected)` / `self_emitted_signal(handle, name, expected)`
* `on_error(handle)` / `on_success(handle)` / `is_loading(handle)`

## Example

```rust
let tos = use_shorthand("tos-checkbox".to_string());

Checkbox {
    ctx: tos,
    name: "tos-check",
    save_state_scope: SaveStateScope::Route,
    emit_signal: vec![
        EmitSignal::new("tos_accepted", SignalScope::Global)
            .on(EmissionCondition::OnChecked),
    ],
    on_async: move |accepted| Box::pin(async move {
        // save_tos_consent(accepted).await.map_err(|e| e.to_string())
        Ok(())
    }),
    CheckboxIndicator { "✅" }
}

```

