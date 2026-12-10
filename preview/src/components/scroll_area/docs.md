The ScrollArea component is used to create a scrollable container for its children. It can be used to enable scrolling for content that overflows the available space.

## Component Structure

```rust
// The ScrollArea component wraps all scrollable content.
ScrollArea {
    // The direction in which the scroll area can scroll. Can be one of Horizontal, Vertical, or Both.
    scroll_direction: ScrollDirection::Vertical,
    // The content of the scrollable area
    {children}
}
```

## Shorthand Usage

Any component function can also use `#[shorthand("ComponentId")]` (re-exported as `dioxus_primitives::shorthand_component`) to automatically register its mounted instance with the shared shorthand runtime bus and expose `use_shorthand("ComponentId")` conditions.
