The DatePicker component is used to display a date input and a Calendar popover, allowing users to enter or select a date value.

## Component Structure

```rust
DatePicker {
    // The currently selected date in the date picker (if any).
    selected_date,
    on_value_change: move |v: Option<Date>| {
        // This callback is triggered when a date is selected in the
        // calendar or the user entered it from the keyboard.
        // The date parameter contains the selected date.
    },
    // Optional number of pre-composed calendar months to show in the popover.
    month_count: 1,
    // Optional placeholder formatters for the input fields.
    on_format_day_placeholder: || "D",
    on_format_month_placeholder: || "M",
    on_format_year_placeholder: || "Y",
}
```

The styled `DatePicker` and `DateRangePicker` render the input, trigger, popover content, and calendar by default.

## Shorthand Attributes

| Attribute | Type | Default | Description |
| --- | --- | --- | --- |
| `ctx` | `ShorthandCtx` | `None` | String key (`"my-id"`) or `ShorthandHandle` from `use_shorthand(id)` for persistence, bus targeting, and condition checks |
| `state` | `Option<ComponentState>` | `None` | Custom/override state (`Idle`, `Disabled`, `Loading`, `Error`) |
| `auto_state` | `bool` | `true` | Automatically sets `Loading` and `Error` from the shorthand handle |
| `on_signal_received` | `Vec<SignalSubscription>` | `[]` | Named signal subscriptions required to receive scoped signals |
| `property_bindings` | `Vec<PropertyBinding>` | `[]` | Explicit typed property bindings invoked by incoming signals |
