# nsh-antd

[![License: MIT](https://img.shields.io/badge/License-MIT-blue.svg)](LICENSE)
[![Native Shell](https://img.shields.io/badge/Native%20Shell-0.7.2-green.svg)](https://nsh.dev)

Ant Design components for [Native Shell (NSH)](https://nsh.dev) — **one Rust implementation, usable from both Rust and TSX apps**.

[中文文档](README.zh-CN.md) · [Full component list](COMPONENTS.md) · [Gallery](examples/gallery) · [GitHub](https://github.com/yipanbo/nsh-antd)

---

## What this is

`nsh-antd` is an Ant Design 5/6-style component library for NSH. It follows the same architecture as Longbridge's `nsh-omarchy`: a single Rust native module (`#[native_module("nsh-antd")]`) registers every component once, and NSH exports them to both Rust and TypeScript with consistent APIs.

**Design principle:** behavior, focus management, accessibility, and platform differences come from [`nsh/base`](https://github.com/longbridge/nsh); this crate owns the Ant Design visual layer, tokens, and component API. It does not reinvent keyboard navigation, popovers, or focus rings.

### Why a Rust module instead of pure TSX

| | Pure TSX module | Rust module (this project) |
|---|---|---|
| TSX apps | ✅ | ✅ |
| Rust apps | ❌ | ✅ |
| Type declarations | Hand-maintained | Generated from Rust types |
| Reuse `nsh/base` behavior | Via TSX wrappers | Direct, same as native |
| Cost | No Rust toolchain needed | App builds need Rust (NSH handles it) |

### Status

- **108 registrations**: 90 components + 2 imperative modules (`message` / `notification`) + `DataTable` + 16 interactive chart components.
- `cargo check`: clean, zero warnings.
- `nsh check` in the gallery: TypeScript type-check + host build both pass.
- AntD 5/6 component system fully covered. Heavy renderers stay lightweight (see [Trade-offs](#trade-offs)); their full implementations are available through `nsh/base` components registered in the same module.

---

## Prerequisites

- **Rust 1.85+** — the crate uses `edition = "2024"`; older toolchains cannot compile it.
- **Native Shell CLI 0.7.2** (`nsh`) — the version this library is built and verified against. TSX apps need it to build the native host.
- No separate install of `nsh/base` is needed; it is pulled in as a dependency.

> The gallery's first build compiles the full native host at `opt-level=3` and can take tens of minutes. This is a one-time cost; later checks use the cache.

## Installation

### TSX app

The library is published on [crates.io](https://crates.io/crates/nsh-antd). Since it is a Rust nshm, add it by version and (optionally) the bundled theme to your `nsh.json`:

```jsonc
{
  "dependencies": {
    "nsh-antd": "^0.1"
  },
  "theme": "<path to the fetched crate>/themes/antd.json"
}
```

Or use a local clone while developing:

```jsonc
{
  "dependencies": {
    "nsh-antd": { "path": "../path/to/nsh-antd" }
  },
  "theme": "../path/to/nsh-antd/themes/antd.json"
}
```

Then import components directly:

```tsx
import { Button, Input, Space } from "nsh-antd";

<Space>
  <Button label="Save" variant="primary" onPress={save} />
  <Input placeholder="Name" onChange={({ value }) => name.set(value)} />
</Space>
```

### Rust app

Add the crate to `Cargo.toml`:

```toml
[dependencies]
nsh-antd = "0.1"
```

Use a path dependency instead when working from a local clone:

```toml
[dependencies]
nsh-antd = { path = "../nsh-antd" }
```

Components are ordinary Rust constructors; events are closures:

```rust
use nsh_antd::{button, ButtonVariant};

button()
    .label("Save")
    .variant(ButtonVariant::Primary)
    .on_press(|_| { /* save */ })
```

---

## Quick start

### A small form (TSX)

```tsx
import { ConfigProvider, Form, FormItem, Input, Button, message, MessageHost } from "nsh-antd";
import { signal } from "nsh";

const name = signal("");

function App() {
  return (
    <ConfigProvider primary="#1677ff">
      <MessageHost />
      <Form layout="vertical">
        <FormItem label="Name" required>
          <Input value={name()} onChange={({ value }) => name.set(value)} />
        </FormItem>
        <Button
          label="Submit"
          variant="primary"
          onPress={() => message.success(`Hello, ${name()}!`)}
        />
      </Form>
    </ConfigProvider>
  );
}
```

### Conventions

- Rust `snake_case` ↔ TSX `camelCase` (e.g. `default_value` → `defaultValue`).
- Enum variants: `ButtonVariant::Primary` → `"primary"`.
- Props are objects; events are object-shaped: `onChange={({ value }) => ...}`.
- Colors are `#rrggbb` strings across the boundary and render as adaptive (light/dark) colors internally.
- Dates are ISO strings (`YYYY-MM-DD`, `HH:mm`, or full timestamps); no `Date` object crosses the Rust/JS boundary.

---

## Components by task

The complete list with base-layer mappings is in [COMPONENTS.md](COMPONENTS.md). Grouped here for discovery:

**General & typography** — `Button`, `Text`, `Title`, `Paragraph`, `Flex`, `Space`, `Divider`, `Card`

**Data entry** — `Input`, `TextArea`, `InputNumber`, `Checkbox`, `Switch`, `Radio`/`RadioGroup`, `Select`, `AutoComplete`, `Rate`, `Slider`, `DatePicker`, `TimePicker`, `ColorPicker`, `Form`/`FormItem`, `Cascader`, `TreeSelect`, `Mentions`, `Upload`, `Transfer`

**Navigation** — `Menu`, `Dropdown`, `Breadcrumb`, `Pagination`, `Steps`, `Anchor`, `Tabs`/`Tab`, `Collapse`, `Carousel`, `FloatButton`, `Tour`

**Data display** — `Table`, `DataTable` (virtualized), `Descriptions`, `List`, `Timeline`, `Tree`, `Avatar`/`AvatarGroup`, `Badge`, `Tag`, `Statistic`, `StatisticCountdown`, `Segmented`, `QRCode`, `Image`, `Calendar`, `DataGrid`

**Feedback & overlays** — `Alert`, `Progress`, `Spin`, `Result`, `Skeleton`, `Tooltip`, `Popover`, `Popconfirm`, `Drawer`, `Modal`, `Watermark`, `Affix`

**Message & notification** — static `Message`/`Notification` cards, plus imperative `message.*` / `notification.*` (below)

**Layout** — `Row`/`Col` (24-column grid), `Layout`/`Header`/`Sider`/`Content`/`Footer`, `Splitter`/`SplitterPane`

**Charts** — lightweight `Chart`, plus the full interactive `plot` family: `Plot`, `Line`, `Area`, `Bar`, `Pie`, `Rule`, `Dot`, `Cell`, `Grid`, `Arc`, `RadialLine`, `RadialGrid`, `Sankey`, `Treemap`, `PlotAxis`, `PlotLabel`

**Theming** — `ConfigProvider`

### Representative snippets

```tsx
import {
  ConfigProvider, Row, Col, Splitter, SplitterPane, Cascader, TreeSelect,
  Transfer, QRCode, DataTable, Plot, Line, Bar, Pie,
} from "nsh-antd";

<ConfigProvider primary="#1677ff">
  <Row gutter={16}>
    <Col span={12}>Left</Col>
    <Col span={12}>Right</Col>
  </Row>
</ConfigProvider>

<Splitter>
  <SplitterPane size={200}>Sidebar</SplitterPane>
  <SplitterPane>Main content</SplitterPane>
</Splitter>

<Transfer dataSource={items} targetKeys={["a"]} />
<Cascader options={tree} value={[]} />
<TreeSelect treeData={tree} onChange={({ key }) => setKey(key)} />
<QRCode value="https://nsh.dev" size={160} errorLevel="h" includeMargin />
```

### Imperative messages and notifications

Mount each host **once** near the app root, then call the module anywhere:

```tsx
import {
  message, notification, MessageHost, NotificationHost,
} from "nsh-antd";

function App() {
  return (
    <>
      <MessageHost />        {/* top-center */}
      <NotificationHost />   {/* top-right */}
      {/* ... */}
    </>
  );
}

message.info("Heads up");
message.success("Saved");
message.warning("Careful");
message.error("Failed");
message.loading("Working…");
message.open({ content: "Done", tone: "success", duration: 4000 });
message.destroy();

notification.info("New mail");
notification.success("Uploaded");
notification.open({
  content: "New mail",
  description: "You have 1 unread message.",
  tone: "info",
});
notification.destroy();
```

`success/info/warning/error/loading` take a single string. Use `open()` for tone, description, and custom duration (milliseconds). Notices auto-dismiss, support swipe-to-close and screen-reader announcement via `nsh/base`'s toast stack.

### Virtualized table and interactive charts

```tsx
import { DataTable, Plot, Line, Bar, Pie } from "nsh-antd";

const rows = Array.from({ length: 2000 }, (_, i) => ({
  id: i + 1,
  name: `Row ${i + 1}`,
  value: i % 100,
}));

// Only visible rows are built; sorting, selection, column resize/move, sticky columns.
<DataTable
  columns={[
    { key: "id", title: "ID", width: 90 },
    { key: "name", title: "Name" },
  ]}
  data={rows}
  stripe
  rowSelectable
/>

// Charts read data from the parent Plot; Pie has no own `data` prop.
<Plot data={rows} x="name" y="value"><Line dot /></Plot>
<Plot data={rows} x="name" y="value"><Bar /></Plot>
<Plot data={rows}><Pie value="value" /></Plot>
```

---

## Theming

Two layers:

1. **Rust components** use `src/tokens.rs` — AntD 5 seed tokens with `AdaptiveColor` for light/dark. `ConfigProvider` can override the primary color at runtime via `provide_context`; children read it with `current_primary()`.
2. **TSX utility classes** come from `themes/antd.json` (`bg-primary`, `text-primary`, etc.). Add it to `nsh.json` as shown above.

```tsx
<ConfigProvider primary="#1677ff">
  {/* subtree uses the overridden primary */}
</ConfigProvider>
```

Colors cross the boundary as `#rrggbb` strings so Rust and TSX agree exactly.

---

## Development & verification

```bash
# Component library itself (fast, seconds) — compile + registration check
cargo check --manifest-path Cargo.toml

# Gallery: TypeScript type-check + host build
cd examples/gallery
nsh check
nsh test
nsh run
```

The gallery's first `nsh check` compiles the full host with `nsh-base` features at `opt-level=3`, which can take tens of minutes and a lot of memory. Subsequent checks hit the cache and finish in seconds. If memory is tight:

```bash
CARGO_BUILD_JOBS=2 CARGO_PROFILE_DEV_DEBUG=0 nsh check
```

---

## Project structure

| Path | Purpose |
|---|---|
| `src/tokens.rs` | AntD 5 seed tokens and adaptive light/dark colors |
| `src/button.rs`, `src/data_entry.rs`, … | Component implementations (behavior reused from `nsh/base`) |
| `src/higher_layout.rs` | `ConfigProvider`, Grid, Layout, Splitter, Transfer, Countdown |
| `src/ecosystem.rs` | `Cascader`, `TreeSelect`, `Mentions`, `Upload`, `Flex`, `Markdown`, `Chart`, `CodeBlock`, `DataGrid` |
| `src/imperative_notice.rs` | Imperative `message`/`notification` modules and host components |
| `src/lib.rs` | `#[native_module("nsh-antd")]` — registers all components and modules |
| `themes/antd.json` | Theme tokens for TSX apps |
| `examples/gallery/` | TSX demo app (all components) |
| `COMPONENTS.md` | Full component list with batch history and base-layer mappings |

---

## Trade-offs

NSH has no DOM/CSS. Components that are visual-only in AntD (Grid, Layout, Flex, Transfer, watermark, skeleton, etc.) are built with `view` + AntD tokens. Platform interactions (date picker, select, menu, tooltip, splitter, tree) reuse `nsh/base` so focus, keyboard, and a11y behave natively.

Four components are intentionally **lightweight presentations**: `Chart`, `Markdown`, `CodeBlock`, `DataGrid`. They render AntD-styled visuals without bundling a heavy renderer. For full capability use the counterparts registered in the same module:

| Lightweight | Full implementation |
|---|---|
| `Chart` | `Plot` + `Line` / `Bar` / `Pie` / `Area` / … |
| `DataGrid` | `DataTable` (virtualized, sorting, selection, column resize) |
| `Markdown` | `nsh/base` `TextView` |
| `CodeBlock` | `nsh/base` `Editor` |

`QRCode` is **real encoding** via the `qrcode` crate (scannable, configurable EC level and quiet zone). `Upload` renders the file list and drop zone; the platform file chooser is the host app's responsibility.

---

## Contributing

Issues and PRs are welcome. This project aims to eventually land in the upstream Native Shell repository, so please keep these points in mind:

- **Behavior belongs in `nsh/base`.** If a component needs keyboard/focus/popup behavior, prefer reusing or improving `nsh/base` over implementing it here.
- **One implementation, two frontends.** Every component must be registered in `src/lib.rs` so both Rust and TSX see it; do not maintain a parallel TSX-only copy.
- **Cross-boundary types:** props → `Props` / `PropEnum`, data objects → `JsObject` with plain fields, enums → `PropEnum` with `#[default]`. Dates/colors are strings.
- **Keep `cargo check` clean** and, when touching gallery-facing APIs, run `nsh check` in `examples/gallery` so generated declarations stay valid.
- **Document new components** in `COMPONENTS.md` and add a demo to `examples/gallery/App.tsx`.

Before contributing upstream, align naming and token strategy with the upstream NSH conventions.

---

## License

MIT — see [LICENSE](LICENSE).

Native Shell and `nsh/base` are copyright Longbridge. This project is an independent community component library and is not affiliated with Longbridge.
