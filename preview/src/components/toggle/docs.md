The Toggle component is used to create a toggle button that can be pressed or unpressed. It is useful for creating a binary option, such as enabling or disabling a feature, with built-in support for optimistic async updates, state persistence, and scoped signals.

## Component Structure

```rust
// The Toggle component is used to create a toggle button that can be pressed or unpressed.
Toggle {
    // The contents of the toggle button.
    "Bold",
}

```

Rendered DOM attributes:

* `data-state`: `"on"` | `"off"`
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
| `bind_pressed` | `Option<String>` | `None` | Signal name whose `Bool` payload updates `pressed` via the component setter |
| `property_bindings` | `Vec<PropertyBinding>` | `[]` | Explicit typed property bindings invoked by incoming signals |
| `on_async` | `Option<AsyncToggleAction>` | `None` | Async/server callback receiving the target `bool` pressed state |
| `optimistic` | `bool` | `true` | Flips immediately and rolls back on `Err`; if `false`, waits for `Ok(())` |
| `on_success` | `Option<EventHandler<()>>` | `None` | Callback invoked when `on_async` returns `Ok(())` |
| `on_error` | `Option<EventHandler<String>>` | `None` | Callback invoked when `on_async` returns `Err(msg)` |

## Condition Helpers

* `is_checked(handle)` — `true` when the toggle is currently pressed (`"on"`)
* `self_received_signal(handle, name, expected)` / `self_emitted_signal(handle, name, expected)`
* `on_error(handle)` / `on_success(handle)` / `is_loading(handle)`

## Example

```rust
let bold = use_shorthand("bold-toggle".to_string());

Toggle {
    ctx: bold,
    save_state_scope: SaveStateScope::Route,
    emit_signal: vec![
        EmitSignal::new("format_bold", SignalScope::Dir("src/editor/".to_string()))
            .on(EmissionCondition::OnToggle),
    ],
    on_async: move |active| Box::pin(async move {
        // save_editor_pref(active).await.map_err(|e| e.to_string())
        Ok(())
    }),
    em { "B" }
}

```

