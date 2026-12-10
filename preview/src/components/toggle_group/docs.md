The Toggle Group component is used to create a group of toggle buttons that allows the user to select one or more options from a set. It is useful for creating a set of options.

## Component Structure

```rust
// The ToggleGroup component wraps all toggle items in the group.
ToggleGroup {
    // The orientation of the toggle group, true for horizontal and false for vertical.
    horizontal: true,
    // The toggle item represents each individual toggle button in the group.
    ToggleItem {
        // The index of the toggle item, used to determine the order in which items are focused.
        index: 0,
        // The contents of the toggle item button
        {children}
    }
}
```

## Shorthand Attributes

| Attribute | Type | Default | Description |
| --- | --- | --- | --- |
| `ctx` | `ShorthandCtx` | `None` | String key (`"my-id"`) or `ShorthandHandle` from `use_shorthand(id)` for persistence, bus targeting, and condition checks |
| `state` | `Option<ComponentState>` | `None` | Custom/override state (`Idle`, `Disabled`, `Loading`, `Error`) |
| `auto_state` | `bool` | `true` | Automatically sets `Loading` and `Error` from the shorthand handle |
| `save_state_scope` | `SaveStateScope` | `Component` | Persistence scope (`Component`, `Route`, `Time(Duration)`, `Reload`) |
| `emit_signal` | `Vec<EmitSignal>` | `[]` | Scoped signals emitted on `OnChange` |
| `on_signal_received` | `Vec<SignalSubscription>` | `[]` | Named signal subscriptions required to receive scoped signals |
| `property_bindings` | `Vec<PropertyBinding>` | `[]` | Explicit typed property bindings invoked by incoming signals |
