# nsh-antd

[![License: MIT](https://img.shields.io/badge/License-MIT-blue.svg)](LICENSE)
[![Native Shell](https://img.shields.io/badge/Native%20Shell-0.7.2-green.svg)](https://nsh.dev)

为 [Native Shell (NSH)](https://nsh.dev) 打造的 Ant Design 组件库 —— **一份 Rust 实现，Rust 与 TSX 两端都能用**。

[English](README.md) · [完整组件清单](COMPONENTS.md) · [Gallery 示例](examples/gallery) · [GitHub](https://github.com/yipanbo/nsh-antd)

---

## 这是什么

`nsh-antd` 是按 Ant Design 5/6 规范实现的 NSH 组件库。架构与 Longbridge 官方的 `nsh-omarchy` 一致：用一份 Rust 原生模块（`#[native_module("nsh-antd")]`）注册所有组件，NSH 再把它们同时导出给 Rust 和 TypeScript，两端 API 保持一致。

**设计原则：** 行为、焦点管理、无障碍和平台差异交给 [`nsh/base`](https://github.com/longbridge/nsh)；本仓库只负责 Ant Design 的视觉、token 与组件 API，不重复造键盘导航、弹层定位或焦点环。

### 为什么用 Rust 模块而不是纯 TSX

| | 纯 TSX 模块 | Rust 模块（本项目） |
|---|---|---|
| TSX App | ✅ | ✅ |
| Rust App | ❌ | ✅ |
| 类型声明 | 手工维护 | 由 Rust 类型生成 |
| 复用 `nsh/base` 行为 | 通过 TSX 包装 | 直接复用，与原生一致 |
| 代价 | 不需要 Rust 工具链 | App 构建需要 Rust（NSH 会自动处理） |

### 当前状态

- **108 项注册**：90 个组件 + 2 个命令式模块（`message` / `notification`）+ `DataTable` + 16 个交互图表组件。
- `cargo check`：零警告通过。
- gallery 的 `nsh check`：TypeScript 类型检查与宿主构建均通过。
- AntD 5/6 组件体系全量覆盖。重型渲染器保持轻量呈现（见[取舍](#取舍)），完整能力通过同一模块里注册的 `nsh/base` 组件提供。

---

## 前置要求

- **Rust 1.85+** —— 本 crate 使用 `edition = "2024"`，旧工具链无法编译。
- **Native Shell CLI 0.7.2**（`nsh`）—— 本库基于此版本构建和验证；TSX App 需要它来构建原生宿主。
- 无需单独安装 `nsh/base`，它会作为依赖自动拉取。

> gallery 首次构建会以 `opt-level=3` 编译完整原生宿主，可能耗时几十分钟。这是一次性成本，后续检查会走缓存。

## 安装

### TSX App

本项目已发布到 [crates.io](https://crates.io/crates/nsh-antd)。作为 Rust nshm，在 `nsh.json` 里按版本引入，以及（可选）自带主题：

```jsonc
{
  "dependencies": {
    "nsh-antd": "^0.1"
  },
  "theme": "<拉取到的 crate 路径>/themes/antd.json"
}
```

开发时也可以直接用本地 clone：

```jsonc
{
  "dependencies": {
    "nsh-antd": { "path": "../path/to/nsh-antd" }
  },
  "theme": "../path/to/nsh-antd/themes/antd.json"
}
```

然后直接导入组件：

```tsx
import { Button, Input, Space } from "nsh-antd";

<Space>
  <Button label="Save" variant="primary" onPress={save} />
  <Input placeholder="Name" onChange={({ value }) => name.set(value)} />
</Space>
```

### Rust App

在 `Cargo.toml` 加依赖：

```toml
[dependencies]
nsh-antd = "0.1"
```

从本地 clone 开发时改用路径依赖：

```toml
[dependencies]
nsh-antd = { path = "../nsh-antd" }
```

组件就是普通的 Rust 构造器，事件用闭包：

```rust
use nsh_antd::{button, ButtonVariant};

button()
    .label("Save")
    .variant(ButtonVariant::Primary)
    .on_press(|_| { /* save */ })
```

---

## 快速上手

### 一个小表单（TSX）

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

### 约定

- Rust `snake_case` ↔ TSX `camelCase`（如 `default_value` → `defaultValue`）。
- 枚举：`ButtonVariant::Primary` → `"primary"`。
- Props 是对象；事件是对象形态：`onChange={({ value }) => ...}`。
- 颜色跨边界用 `#rrggbb` 字符串，内部渲染为自适应（浅/深色）颜色。
- 日期用 ISO 字符串（`YYYY-MM-DD`、`HH:mm` 或完整时间戳）；不会有 `Date` 对象跨 Rust/JS 边界。

---

## 按任务找组件

完整的清单及 base 层映射见 [COMPONENTS.md](COMPONENTS.md)。这里按用途归类方便查找：

**通用与排版** — `Button`、`Text`、`Title`、`Paragraph`、`Flex`、`Space`、`Divider`、`Card`

**数据录入** — `Input`、`TextArea`、`InputNumber`、`Checkbox`、`Switch`、`Radio`/`RadioGroup`、`Select`、`AutoComplete`、`Rate`、`Slider`、`DatePicker`、`TimePicker`、`ColorPicker`、`Form`/`FormItem`、`Cascader`、`TreeSelect`、`Mentions`、`Upload`、`Transfer`

**导航** — `Menu`、`Dropdown`、`Breadcrumb`、`Pagination`、`Steps`、`Anchor`、`Tabs`/`Tab`、`Collapse`、`Carousel`、`FloatButton`、`Tour`

**数据展示** — `Table`、`DataTable`（虚拟滚动）、`Descriptions`、`List`、`Timeline`、`Tree`、`Avatar`/`AvatarGroup`、`Badge`、`Tag`、`Statistic`、`StatisticCountdown`、`Segmented`、`QRCode`、`Image`、`Calendar`、`DataGrid`

**反馈与浮层** — `Alert`、`Progress`、`Spin`、`Result`、`Skeleton`、`Tooltip`、`Popover`、`Popconfirm`、`Drawer`、`Modal`、`Watermark`、`Affix`

**消息与通知** — 静态 `Message`/`Notification` 卡片，以及命令式 `message.*` / `notification.*`（见下）

**布局** — `Row`/`Col`（24 栅格）、`Layout`/`Header`/`Sider`/`Content`/`Footer`、`Splitter`/`SplitterPane`

**图表** — 轻量 `Chart`，以及完整交互 `plot` 家族：`Plot`、`Line`、`Area`、`Bar`、`Pie`、`Rule`、`Dot`、`Cell`、`Grid`、`Arc`、`RadialLine`、`RadialGrid`、`Sankey`、`Treemap`、`PlotAxis`、`PlotLabel`

**主题** — `ConfigProvider`

### 代表性代码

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

### 命令式消息与通知

在 App 根部各挂载一次宿主，之后可在任意位置调用：

```tsx
import { message, notification, MessageHost, NotificationHost } from "nsh-antd";

function App() {
  return (
    <>
      <MessageHost />        {/* 顶部居中 */}
      <NotificationHost />   {/* 顶部右侧 */}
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

`success/info/warning/error/loading` 只收一个字符串；需要设置 tone、描述或自定义时长（毫秒）时用 `open()`。通知自动消失、支持滑动关闭和屏幕阅读器播报，这些都复用 `nsh/base` 的 toast 栈。

### 虚拟滚动表格与交互图表

```tsx
import { DataTable, Plot, Line, Bar, Pie } from "nsh-antd";

const rows = Array.from({ length: 2000 }, (_, i) => ({
  id: i + 1,
  name: `Row ${i + 1}`,
  value: i % 100,
}));

// 只构建可视行；支持排序、选择、列宽拖拽/移动、粘性列。
<DataTable
  columns={[
    { key: "id", title: "ID", width: 90 },
    { key: "name", title: "Name" },
  ]}
  data={rows}
  stripe
  rowSelectable
/>

// 图表从父级 Plot 读数据；Pie 自身没有 data prop。
<Plot data={rows} x="name" y="value"><Line dot /></Plot>
<Plot data={rows} x="name" y="value"><Bar /></Plot>
<Plot data={rows}><Pie value="value" /></Plot>
```

---

## 主题

两层机制：

1. **Rust 组件**用 `src/tokens.rs` —— AntD 5 seed token，配合 `AdaptiveColor` 做浅/深色自适应。`ConfigProvider` 可通过 `provide_context` 在运行时覆盖主色，子组件用 `current_primary()` 读取。
2. **TSX 工具类**来自 `themes/antd.json`（`bg-primary`、`text-primary` 等），按上文加入 `nsh.json`。

```tsx
<ConfigProvider primary="#1677ff">
  {/* 子树使用覆盖后的主色 */}
</ConfigProvider>
```

颜色跨边界统一用 `#rrggbb` 字符串，保证 Rust 与 TSX 完全一致。

---

## 开发与验证

```bash
# 组件库本体（快，秒级）—— 编译与注册检查
cargo check --manifest-path Cargo.toml

# gallery：TypeScript 类型检查 + 宿主构建
cd examples/gallery
nsh check
nsh test
nsh run
```

gallery 首次 `nsh check` 会以 `opt-level=3` 全量编译带全部 feature 的 `nsh-base` 宿主，可能耗时几十分钟并占用大量内存；后续检查走缓存，几秒完成。内存紧张时：

```bash
CARGO_BUILD_JOBS=2 CARGO_PROFILE_DEV_DEBUG=0 nsh check
```

---

## 项目结构

| 路径 | 作用 |
|---|---|
| `src/tokens.rs` | AntD 5 seed token 与浅/深色自适应颜色 |
| `src/button.rs`、`src/data_entry.rs` … | 组件实现（复用 `nsh/base` 行为层） |
| `src/higher_layout.rs` | `ConfigProvider`、Grid、Layout、Splitter、Transfer、Countdown |
| `src/ecosystem.rs` | `Cascader`、`TreeSelect`、`Mentions`、`Upload`、`Flex`、`Markdown`、`Chart`、`CodeBlock`、`DataGrid` |
| `src/imperative_notice.rs` | 命令式 `message`/`notification` 模块与宿主组件 |
| `src/lib.rs` | `#[native_module("nsh-antd")]` —— 注册所有组件与模块 |
| `themes/antd.json` | TSX App 用的主题 token |
| `examples/gallery/` | TSX 展示 App（全组件） |
| `COMPONENTS.md` | 完整组件清单、分批历史与 base 层映射 |

---

## 取舍

NSH 没有 DOM/CSS 概念。AntD 里纯视觉的组件（Grid、Layout、Flex、Transfer、水印、骨架屏等）用 `view` + AntD token 实现；平台原生交互（日期选择、Select、Menu、Tooltip、Splitter、Tree）复用 `nsh/base`，保证焦点、键盘和无障碍是原生行为。

有四个组件刻意做成**轻量呈现**：`Chart`、`Markdown`、`CodeBlock`、`DataGrid`。它们渲染 AntD 风格的视觉，但不打包重型渲染器。需要完整能力时用同一模块里注册的对应组件：

| 轻量 | 完整实现 |
|---|---|
| `Chart` | `Plot` + `Line` / `Bar` / `Pie` / `Area` / … |
| `DataGrid` | `DataTable`（虚拟滚动、排序、选择、列宽调整） |
| `Markdown` | `nsh/base` 的 `TextView` |
| `CodeBlock` | `nsh/base` 的 `Editor` |

`QRCode` 是**真实编码**（`qrcode` crate，可扫，可配纠错级别与静默区）。`Upload` 渲染拖拽区与文件列表；平台文件选择器由宿主 App 负责。

---

## 贡献

欢迎 Issues 和 PR。本项目希望最终能进入 Native Shell 上游仓库，因此请注意：

- **行为属于 `nsh/base`。** 组件需要键盘/焦点/弹层行为时，优先复用或改进 `nsh/base`，不要在这里重造。
- **一份实现，两端可用。** 每个组件都要在 `src/lib.rs` 注册，让 Rust 和 TSX 都能看到；不要维护平行的纯 TSX 副本。
- **跨边界类型：** props 用 `Props` / `PropEnum`，数据对象用 `JsObject` 普通字段，枚举用 `PropEnum` 并标 `#[default]`。日期/颜色用字符串。
- **保持 `cargo check` 干净**；改动 gallery 相关 API 时在 `examples/gallery` 跑 `nsh check`，确保生成的类型声明有效。
- **新组件请更新** `COMPONENTS.md`，并在 `examples/gallery/App.tsx` 加演示。

向上游贡献前，请对齐 NSH 上游的命名与 token 约定。

---

## 许可

MIT —— 见 [LICENSE](LICENSE)。

Native Shell 与 `nsh/base` 版权归 Longbridge 所有。本项目是独立的社区组件库，与 Longbridge 无隶属关系。
