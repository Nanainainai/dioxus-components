

## Shorthand Usage

Any component function can also use `#[shorthand("ComponentId")]` (re-exported as `dioxus_primitives::shorthand_component`) to automatically register its mounted instance with the shared shorthand runtime bus and expose `use_shorthand("ComponentId")` conditions.
