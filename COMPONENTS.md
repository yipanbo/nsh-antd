# Ant Design 组件覆盖清单

目标：按 Ant Design 5/6 的组件体系做全量覆盖。实现方式是 **一个 Rust nshm，Rust / TSX 双端导出**；行为与无障碍复用 `nsh/base`，本仓库负责 AntD 视觉与 token。

状态：✅ 已实现（六批全部完成，累计 108 项注册：87 组件/项 + 命令式 message/notification 模块 + 2 个宿主组件 + `DataTable` 虚拟滚动表 + `nsh/base` plot 全家桶 16 个交互图表） · 轻量 Chart 组件保留，完整交互图表直接用 plot 家族

## 第一批：已完成（19 个）

| 分类 | 组件 | Rust / TSX 名 | 依赖的 nsh/base 能力 |
|---|---|---|---|
| 通用 | Button | `Button` | `Button` |
| 排版 | Text / Title / Paragraph | `Text` `Title` `Paragraph` | `text` 元素 |
| 布局 | Space / Divider / Card | `Space` `Divider` `Card` | `view` 元素 |
| 数据展示 | Badge / Tag / Empty / Statistic | `Badge` `Tag` `Empty` `Statistic` | `Button`（Tag 关闭） |
| 数据录入 | Input / TextArea | `Input` `TextArea` | `input` 原生输入框 |
| 数据录入 | Checkbox / Switch | `Checkbox` `Switch` | `Checkbox` `Switch` |
| 反馈 | Alert / Progress / Spin / Result | `Alert` `Progress` `Spin` `Result` | `Button`（Alert 关闭） |

## 后续批次

### 第二批：数据录入（✅ 已完成 13 个 + 延后 4 个）

已实现：`AutoComplete`、`ColorPicker`、`DatePicker`、`Form + Form.Item`、`InputNumber`、`Radio + RadioGroup`、`Rate`、`Select`、`Slider`、`TimePicker`。

延后到第三/五批（在 `nsh/base` 里没有对应行为层、需要专门实现）：`Cascader`（用 Tree + Popup 组合）、`Mentions`（富文本编辑器）、`TreeSelect`（Tree + Select 组合）、`Upload`（依赖平台文件选择 API）。

| 组件 | Rust / TSX 名 | 依赖的 nsh/base 能力 | 值与事件 |
|---|---|---|---|
| Radio / RadioGroup | `Radio` `RadioGroup` | `Radio` `RadioGroup`（roving focus） | `checked: bool`, `onChange({ checked })` |
| Select | `Select` | `Select`（popup / sheet / 键盘） | `options: {value,title}[]`, `onChange({ value })` |
| AutoComplete | `AutoComplete` | `Combobox`（输入过滤） | `onChange({ value })`, `onQueryChange({ query })` |
| InputNumber | `InputNumber` | `NumberInput`（步进键） | `value: number?`, `onChange({ value })` |
| Slider | `Slider` | `Slider`（拖拽 / 键盘 / a11y） | `value: number?`, `onChange({ value })` |
| Rate | `Rate` | 原生 view + press | `value: number`, `onChange({ value })` |
| DatePicker | `DatePicker` | `DatePicker`（日历 / popup） | ISO `YYYY-MM-DD`, `onChange({ value })` |
| TimePicker | `TimePicker` | `TimeField`（分段时间） | `HH:mm`, `onChange({ value })` |
| ColorPicker | `ColorPicker` | `color_area/slider/field` | `#rrggbb`, `onChange({ value })` |
| Form / Form.Item | `Form` `FormItem` | 原生 view 布局 | `layout`, `label`, `required`, `help`, `error` |

### 第三批：数据展示（✅ 已完成 16 个）

Avatar / AvatarGroup, Calendar, Carousel, Collapse, Comment, Descriptions, Image, List, Popover, QRCode, Segmented, Table, Tabs / Tab, Timeline, Tooltip, Tree

| 组件 | 实现 | 复用的 nsh/base 能力 / 说明 |
|---|---|---|
| Avatar / AvatarGroup | `display_data.rs` | `avatar` / `avatar_group`（图片加载、姓名首字母回退、a11y） |
| Tabs / Tab | `display_data.rs` | `tabs` / `tab`（方向键导航、指示器、roving focus）；line / pill 两种 AntD 变体 |
| Collapse | `display_data.rs` | `accordion`（展开/收起、reveal 动画、a11y） |
| Tooltip | `display_data.rs` | `tooltip`（悬停延迟、键盘焦点、Escape 关闭） |
| Popover | `display_data.rs` | `popover`（定位、点按外部/Escape 关闭） |
| Tree | `display_data.rs` | `tree`（展开/选中、方向键、typeahead）；`TreeNode` → `TreeItem` 映射 |
| Calendar | `overlay_data.rs` | `calendar`（日期/范围选择）；ISO `YYYY-MM-DD` 字符串跨边界 |
| Carousel | `overlay_data.rs` | `carousel` + `carousel_content`（滑动、循环） |
| Table | `layout_data.rs` | 纯 `view` 布局，AntD `columns` + `dataSource` API，斑马纹 / 边框 |
| Descriptions | `layout_data.rs` | 纯 `view` 布局，`column` 分行 |
| List | `layout_data.rs` | 纯 `view` 布局，标题 + 描述 |
| Timeline | `layout_data.rs` | 纯 `view` 布局，时间轴 + 连接线 |
| Comment | `layout_data.rs` | 纯 `view` 布局，头像 + 作者 + 内容 |
| Segmented | `layout_data.rs` | 纯 `view` 布局，分段选择器 |
| QRCode | `layout_data.rs` | 第三批时为占位图案；第六批已改为 `qrcode` crate 真实编码（可扫），详见下方 |
| Image | `layout_data.rs` | `nsh_core::element::image`（URL / asset / data URI） |

> 说明：`Table` 是纯 `view` 的 AntD 风格静态表格（`dataSource` 心智）。需要虚拟滚动、排序、选择、列宽调整/移动时，用第六批引入的 `DataTable`（直接注册 `nsh/base` 的成熟实现，`data` 接受行对象数组）。`QRCode` 已在第六批改用 `qrcode` crate 真实编码。

### 第四批：反馈与导航（✅ 已完成 17 个）

Anchor, Breadcrumb, Drawer, Dropdown, Menu, Message, Modal, Notification, Pagination, Popconfirm, Skeleton, Steps, Tour, Watermark, Affix, FloatButton, Result（完善）

| 组件 | 实现 | 复用的 nsh/base 能力 / 说明 |
|---|---|---|
| Menu / Dropdown | `navigation.rs` | `menu` / `menu_item`（键盘导航、布局定位、Escape）；`MenuItem` 用 `JsObject`，`onSelect({ key })` |
| Drawer | `navigation.rs` | `sheet`（边缘滑入、backdrop、swipe、a11y）；`placement` 映射到 base `Placement` |
| Modal | `navigation.rs` | 纯 `view` 居中覆盖层；base 的 `dialog()` 是 ambient action、非视图组件，故用 view 实现 AntD 弹窗 |
| Popconfirm | `navigation.rs` | `popover` + `button`，AntD 气泡确认框 |
| Pagination | `navigation.rs` | `pagination`（页码计算、键盘、a11y），AntD `page`/`total`/`onChange` |
| Breadcrumb | `navigation_view.rs` | 纯 view，面包屑 + 分隔符 |
| Steps | `navigation_view.rs` | 纯 view，横向/纵向步骤条，等待/进行中/完成三态 |
| Skeleton | `navigation_view.rs` | 纯 view 骨架屏（头像 + 占位行） |
| Message / Notification | `navigation_view.rs` | 纯 view 提示条/通知卡；base 的 toast 依赖全局 manager，不适合静态展示，故用 view 实现 AntD 视觉 |
| Anchor | `navigation_view.rs` | 纯 view 锚点导航 + 高亮 |
| Watermark | `navigation_view.rs` | 纯 view 平铺文字水印（NSH 无 CSS background-image） |
| Affix / FloatButton | `navigation_view.rs` | 纯 view 绝对定位固定元素 |
| Tour | `navigation_view.rs` | 纯 view 引导卡，分步 + Next/Finish |
| Result（完善） | `feedback.rs` | 新增 `extra` slot（AntD 的操作区） |

> 说明：`Message`/`Notification` 两个静态展示组件仍在（App 自控显示）。命令式 API 由第六批补齐：`message.*` / `notification.*` 模块（`#[module]`，同 `AlertDialog.show`）配合 `MessageHost` / `NotificationHost` 宿主渲染，详见下方「深度增强」。

### 第五批：高阶与生态（✅ 已完成 21 个）

布局高阶：`ConfigProvider`, `Row`/`Col`（Grid）, `Layout`/`Header`/`Sider`/`Content`/`Footer`, `Splitter`/`SplitterPane`, `Transfer`, `StatisticCountdown`
数据录入补齐：`Cascader`, `TreeSelect`, `Mentions`, `Upload`（第二批延后项，本批补齐）
生态适配：`Flex`, `Markdown`, `Chart`（Plot）, `CodeBlock`（Editor 呈现）, `DataGrid`（DataTable 适配）

| 组件 | 实现 | 复用的 nsh/base 能力 / 说明 |
|---|---|---|
| ConfigProvider | `higher_layout.rs` | `provide_context(AntdConfig)` 注入主题色/尺寸；子组件经 `current_primary()` 读取。`#rrggbb` 走字符串边界 |
| Row / Col | `higher_layout.rs` | 纯 `view` 24 栅格；`relative(span/24)` 定宽、offset 用 pl |
| Layout 系列 | `higher_layout.rs` | 纯 `view` flex 骨架；Header 固定高、Sider 固定宽、Content 弹性、Footer |
| Splitter / SplitterPane | `higher_layout.rs` | `resizable_panel_group` + `resizable_panel`（拖拽/触摸/a11y adjustable）；`vertical` 映射 v_resizable |
| Transfer | `higher_layout.rs` | 纯 view 双栏穿梭视觉；`TransferItem` 用 `JsObject`，app 持有 `targetKeys` |
| StatisticCountdown | `higher_layout.rs` | chrono 解析 ISO 时间戳，格式化 `DD:HH:mm:ss` |
| Cascader | `ecosystem.rs` | `tree`（级联树导航、键盘、typeahead）；`CascaderOption` 递归 `JsObject` |
| TreeSelect | `ecosystem.rs` | `tree`；复用 `crate::TreeNode` 数据；选中经 `onSelectedChange` 上报 |
| Mentions | `ecosystem.rs` | `input`（`on_change` 收 `&str`）+ 静态建议列表；trigger 字符可配 |
| Upload | `ecosystem.rs` | 纯 view 拖拽区 + 文件列表/状态；平台文件选择由宿主负责 |
| Flex | `ecosystem.rs` | 纯 `view` flex（AntD 5.10 布局原语） |
| Markdown | `ecosystem.rs` | 纯 view 富文本呈现；完整渲染交给 base `TextView` |
| Chart | `ecosystem.rs` | 纯 view 柱状图（token 配色）；交互图表交给 base `plot` |
| CodeBlock | `ecosystem.rs` | 纯 view 代码呈现；语法高亮交给 base `Editor` |
| DataGrid | `ecosystem.rs` | 纯 view 紧凑表格；排序/虚拟滚动交给 base `DataTable` |

> 说明：本批总计 21 个组件（含子项），累计注册 **87 项**。NSH 没有 DOM/CSS 概念，Grid/Layout/Flex/Transfer/Markdown/Chart/CodeBlock/DataGrid 用 `view` + AntD token 实现等价视觉；平台原生交互（Splitter、Cascader、TreeSelect、Mentions 输入框）一律复用 `nsh/base`，不自己重造焦点与拖拽。重型渲染器（真实 QR 编码、完整 Markdown/LaTeX、语法高亮、交互图表、虚拟滚动表格）保持轻量呈现 API，需要完整能力时直接用 `nsh/base` 对应模块。

### 第六批：深度增强（✅ 已完成）

| 能力 | 实现 | 说明 |
|---|---|---|
| QRCode 真实编码 | `layout_data.rs` + `qrcode` crate | `QrCode::new/with_error_correction_level(...).to_colors()` 生成真实矩阵，`EcLevel` L/M/Q/H 可配，`includeMargin` 静默区；不再是占位图案 |
| 命令式 `message.*` | `imperative_notice.rs` | `#[module] message`：`success/info/warning/error/loading/open/destroy`；全局 `ToastManager` + 顶部居中 `MessageHost` 渲染，自动 3s 消失、 swipe 关闭、a11y |
| 命令式 `notification.*` | `imperative_notice.rs` | `#[module] notification`：同款 API + `description`，顶部右侧 `NotificationHost` 渲染，默认 4.5s |
| 命令式选项 | `NoticeOptions` | `{ content, tone, description?, duration? }`（毫秒），两个模块 `open()` 共用 |
| 虚拟滚动表格 `DataTable` | `lib.rs` 注册 `nsh_base::DataTable` | 直接引入 base 成熟实现：只构建可视行，支持双向滚动、排序、行/列/单元格选择、列宽拖拽与移动、粘性列、`rowCount` 分页；`data` 接受行对象/数组，`T[]` 泛型 |
| 交互图表（plot 家族） | `lib.rs` 注册 `nsh_base::plot` 全套 16 个 | `Plot` + `Line`/`Area`/`Bar`/`Pie`/`Rule`/`Dot`/`Cell`/`Grid`/`Arc`/`RadialLine`/`RadialGrid`/`Sankey`/`Treemap`/`PlotAxis`/`PlotLabel`/`PlotAppearScope`：数据驱动、悬浮提示、动画、键盘导航；`data` 为行对象数组，`y`/`x` 字段访问器 |

TSX 用法：
```tsx
import { message, notification, MessageHost, NotificationHost } from "nsh-antd";
// 在 App 根部各挂载一次宿主：
// <MessageHost /><NotificationHost />
message.success("Saved");
message.error("Failed");                                   // 便捷方法只收字符串
message.open({ content: "Failed", duration: 5000 });        // 带参数用 open()
notification.open({ content: "New mail", description: "…", tone: "info" });
```

## API 约定

- Rust 构造器：`nsh_antd::button().label("Save").variant(ButtonVariant::Primary)`。
- TSX 导入：`import { Button } from "nsh-antd"`，`<Button label="Save" variant="primary" onPress={...} />`。
- Rust `snake_case` → TSX `camelCase`；枚举 `Primary` → `"primary"`。
- 事件对象化：`onChange={({ checked }) => ...}`、`onChange={({ value }) => ...}`。
- 所有颜色都是 `AdaptiveColor`（浅/深），跟随系统外观。
