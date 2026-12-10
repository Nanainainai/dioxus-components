<div align="center">
  <h1>Dioxus Components (Shorthand Fork)</h1>
  <p><strong>Accessible, customizable components for Dioxus — extended with an experimental declarative shorthand layer.</strong></p>
</div>

<div align="center">
  <!-- Crates version -->
  <a href="https://crates.io/crates/dioxus-primitives">
    <img src="https://img.shields.io/crates/v/dioxus-primitives.svg?style=flat-square"
    alt="Crates.io version" />
  </a>
  <!-- Downloads -->
  <a href="https://crates.io/crates/dioxus-primitives">
    <img src="https://img.shields.io/crates/d/dioxus-primitives.svg?style=flat-square"
      alt="Download" />
  </a>
  <!-- docs -->
  <a href="https://docs.rs/dioxus-primitives">
    <img src="https://img.shields.io/badge/docs-latest-blue.svg?style=flat-square"
      alt="docs.rs docs" />
  </a>
</div>

---

<br/>

> **Status: Early Beta (`v0.1.0`) — Not Production-Ready**
>
> This fork was developed with AI assistance as an experimental extension on top of `DioxusLabs/components` (targeting Dioxus `0.7.8`). It is **not production-ready** and is **intended to remain separate from the upstream `main` branch** due to its distinct philosophy, runtime architecture, and target use cases.

## What It Is

Dioxus Components (Shorthand Fork) is a fork of `DioxusLabs/components` that keeps the unstyled WAI-ARIA [Dioxus primitives](https://crates.io/crates/dioxus-primitives) and shadcn-styled `preview` components intact while adding an opt-in **declarative shorthand behavioral, state, and signal layer** (`primitives/src/shorthand`, `primitives/src/condition`, and `#[shorthand("...")]`).

Instead of treating every component solely as a low-level UI building block that requires manual external wiring, components in this fork can optionally participate in a runtime instance registry, scoped signal bus, state persistence layer, and inline async/validation lifecycle directly through props.

## What Hassle It Solves

- **Eliminates Prop-Drilling & Signal-Hoisting**: In large Dioxus applications with deep or branching component trees, connecting a trigger in one branch (e.g., a toolbar button, sidebar action, or nested card) to UI or state in another branch normally forces you to hoist `Signal`s up to a shared ancestor, thread callbacks through unrelated intermediate components, or set up ad-hoc contexts for every interaction.
- **Cuts Out Repetitive Per-Component Boilerplate**: Removes the need to repeatedly hand-wire loading/error/success flags, async task wrappers, input validation/formatting glue, and prop-to-signal synchronization across `Button`, `Input`, `Textarea`, `Dialog`, `Switch`, `Select`, and other controls.
- **Decouples Cross-Branch Coordination**: Components can emit and listen to scoped signals (`Component`, `File`, `Dir`, `Route`, `Global`) by key or handle without intermediate parent components knowing anything about the interaction.

## Philosophy & How It Differs from `main`

- **Upstream `DioxusLabs/components` (`main`)** focuses strictly on minimal, unstyled WAI-ARIA primitives and copy-paste shadcn components. All state management, async lifecycles, and cross-component communication are left to explicit user-written signals and callbacks.
- **This Fork (Shorthand Layer)** embraces an **opt-in, declarative component-wiring philosophy**. Components can declare their identity (`ctx`), emit/receive scoped signals, bind props to signals, persist state across scopes, and handle async workflows inline—while remaining backwards-compatible with standard Dioxus props when shorthand props are omitted.
- **Why It Stays Separate from `main`**: The shorthand layer introduces an opinionated thread-local runtime registry/bus (`ShorthandCtx`, `SignalTransaction`, `SaveStateScope`) and higher-level component props (`on_async`, `validate`, `format`, `accepted_value`, `emit_signal`, `property_bindings`). Keeping this separate from `main` preserves upstream's minimal-primitives philosophy while letting this fork serve larger, heavily branched app architectures.

## Shorthand Features (`v0.1.0`)

- **Unified `ShorthandCtx` (`ctx` prop)**: Merges component identity and state persistence into a single `ctx` prop (accepting a `&str`/`String` key, a `ShorthandHandle`, or `None`) with automatic mount registration and unmount cleanup.
- **Runtime Instance Registry & Proc-Macro**: Separates declared `component_id` from mounted `ComponentInstanceId`, with `#[shorthand("Id")]` (`dioxus_primitives::shorthand_component`) for component registration and `build.rs` duplicate-ID checks.
- **Scoped Signal Bus (`EmitSignal`, `SignalTransaction`)**: Send and receive typed signals (`SignalKind`, `SignalPayload`) across components with `SignalScope` (`Component`, `File`, `Dir`, `Route`, `Global`), `EmissionCondition` (`OnClick`, `OnToggle`, `OnChange`, `OnOpen`, `OnClose`, `OnSuccess`, `OnError`), `OneShot` / `Timed` / `Persistent` lifetimes, `allow_self_delivery`, and `public_emission` / `public_receiving`.
- **Property Bindings & Scoped State**: `PropertyBinding` (`bind_bool`, `bind_string`, `bind_i32`) for syncing component props to incoming signals, plus `ComponentState` and `SaveStateScope` (`Component`, `Route`, `Time`, `Reload`).
- **Condition Helpers & Attribute Paths**: `condition::{is_loading, on_error, on_success, is_checked}`, signal inspection helpers (`self_emitted_signal`, `self_received_signal`, `component_emitted_signal`, `component_received_signal`, `registered_instances`), and `AttributePath::parse`.
- **Async & Input Shorthands**: `AsyncAction`, `AsyncToggleAction`, `AsyncStringAction`, `AsyncOptionStringAction`, `RouteAction`, and shorthand props on `Input` / `Textarea` (`value`, `default_value`, `on_value_change`, `bind_value`, `validate`, `format`, `accepted_value`, `on_async`, `on_success`, `on_error`), documented across all `preview/src/components/*/docs.md` files.

## Use Cases

- **Large Systems with Complex Component Tree Branching**: Multi-panel dashboards, enterprise workspaces, split views, and deeply nested modular UIs where distant or sibling branches need to trigger dialogs, toggle panels, update inputs, or react to async outcomes without hoisting signals through unrelated parent layers.
- **Async-Heavy Workflows & Forms**: Controls and forms that benefit from inline loading, success, error, formatting, and validation lifecycles (`on_async`, `on_success`, `on_error`, `validate`, `format`, `accepted_value`) and `condition` helpers.
- **Scoped UI State Across Navigation**: Retaining or isolating component state by component, route, time window, or reload via `SaveStateScope`.
- **Rapid Prototyping & Ergonomics Experiments**: Building complex interactive flows quickly and exploring higher-level Dioxus `0.7` patterns without modifying upstream `DioxusLabs/components:main`.

## Getting started (Using This Branch: `v0.7`)

### 1. Download / Clone This Branch

```sh
git clone -b v0.7 --single-branch https://github.com/Nanainainai/dioxus-components.git
cd dioxus-components
```

### 2. Use `dioxus-primitives` in Your Dioxus `0.7.8` Project

Point your project's `Cargo.toml` directly to this fork's `v0.7` branch:

```toml
[dependencies]
dioxus = "0.7.8"
dioxus-primitives = { git = "https://github.com/Nanainainai/dioxus-components.git", branch = "v0.7", package = "dioxus-primitives" }
```

Or, if you cloned the repository locally next to your project:

```toml
[dependencies]
dioxus-primitives = { path = "../dioxus-components/primitives" }
```

### 3. Add Styled Components from This Branch

`dx components add` pulls from upstream `DioxusLabs/components` by default, so to use the shorthand-enabled shadcn components from this fork:

1. Copy the component folder(s) you need from `preview/src/components/<component>/` (for example `button`, `input`, `dialog`, `switch`) into your app's `src/components/` directory.
2. Copy the theme stylesheet (`preview/assets/dx-components.css`) if you haven't already set up Dioxus Components styling.
3. Check each component's `docs.md` in `preview/src/components/<component>/docs.md` for `## Shorthand Attributes` and `## Shorthand Usage` examples.

### Using with Dioxus 0.7

The `main` branch targets Dioxus 0.8. Components compatible with Dioxus 0.7 live on the `v0.7` branch.

- **`dx 0.7.11+`**: defaults to the `v0.7` branch automatically.
- **`dx 0.7.0`–`0.7.10`**: pin the registry to `origin/v0.7` in `Dioxus.toml` (the `origin/` prefix is required on `0.7.0`–`0.7.10` and also works on `0.7.11+`):

```toml
[components.registry]
git = "https://github.com/dioxuslabs/components"
rev = "origin/v0.7"
```

Or pass the flags per command:

```sh
dx components add button --git https://github.com/dioxuslabs/components --rev origin/v0.7
```

If an older `dx` previously cached `main`, run `dx components clean` to clear the local cache.

## Contributing

### Project structure

This repository contains four workspace crates:
- `dioxus-primitives`: The core unstyled component library (with the experimental `shorthand` and `condition` modules).
- `preview`: A Dioxus application that showcases the components from `dioxus-primitives` with shadcn-styled versions and shorthand docs.
- `dioxus-attributes`: Proc-macro crate providing `#[shorthand("...")]`.
- `test-harness`: Shared test utilities for `dioxus-primitives`.

### Adding new components

If you want to add a new component, you should:
1. If there is any new interaction logic or accessibility features required, implement an unstyled component in the `dioxus-primitives` crate. When adding components to the primitives library, ensure:
    - It adheres to the [WAI-ARIA Authoring Practices for accessibility](https://www.w3.org/WAI/standards-guidelines/aria/).
    - All styling can be modified via props. Every element should spread attributes and children from the props
2. In the `preview` crate, create a styled version of the component using shadcn styles. This will serve as an example of how to use the unstyled component and serve as the styled version `dx components` will add to projects.
3. Add tests in `playwright` to ensure the component behaves as expected.

### Testing changes

The components use a combination of unit tests with cargo, css linting, and end-to-end tests with Playwright.

To run the unit tests for the `dioxus-primitives` crate, use:

```sh
cargo test -p dioxus-primitives
```

To run the CSS linting, use:

```sh
cd preview
npm install
npx stylelint "src/**/*.css"
```

To run the Playwright end-to-end tests, use:

```sh
cd playwright
npm install
npx playwright test
```

### Running the preview

To test your changes, you can run the preview application. For a desktop build, use:

```sh
dx serve -p preview --desktop
```

or for the web build:

```sh
dx serve -p preview --web
```

## License

This project is dual licensed under the [MIT](./LICENSE-MIT) and [Apache 2.0](./LICENSE-APACHE) licenses.

Unless you explicitly state otherwise, any contribution intentionally submitted for inclusion in this repository, by you, shall be licensed as MIT or Apache 2.0, without any additional terms or conditions.
