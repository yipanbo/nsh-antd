//! Ant Design components for Native Shell.
//!
//! One Rust nshm: the same components are called from Rust apps and imported
//! by TSX apps as `nsh-antd`. Behavior and accessibility come from `nsh/base`;
//! this crate owns the Ant Design look and tokens.

pub mod button;
pub mod data_entry;
pub mod datetime;
pub mod display;
pub mod display_data;
pub mod ecosystem;
pub mod feedback;
pub mod form;
pub mod higher_layout;
pub mod imperative_notice;
pub mod layout;
pub mod layout_data;
pub mod navigation;
pub mod navigation_view;
pub mod numeric;
pub mod overlay_data;
pub mod picker;
pub mod selection;
pub mod tokens;
pub mod typography;

pub use button::{Button, ButtonEvent, ButtonProps, ButtonShape, ButtonSize, ButtonVariant};
pub use data_entry::{
    Checkbox, CheckboxEvent, CheckboxProps, Input, InputEvent, InputProps, Switch, SwitchEvent,
    SwitchProps, TextArea, TextAreaEvent, TextAreaProps,
};
pub use datetime::{
    DatePicker, DatePickerEvent, DatePickerProps, TimePicker, TimePickerEvent, TimePickerProps,
};
pub use display::{
    Badge, BadgeProps, Empty, EmptyProps, PresetColor, Statistic, StatisticProps, Tag, TagEvent,
    TagProps,
};
pub use display_data::{
    Avatar, AvatarGroup, AvatarGroupProps, AvatarProps, Collapse, CollapseProps, Popover,
    PopoverProps, Tab, TabEvent, TabProps, Tabs, TabsProps, TabsVariant, Tooltip, TooltipProps,
    Tree, TreeEvent, TreeNode, TreeProps,
};
pub use ecosystem::{
    Cascader, CascaderEvent, CascaderOption, CascaderProps, Chart, ChartProps, CodeBlock,
    CodeBlockProps, DataGrid, DataGridProps, Flex, FlexDirection, FlexProps, Markdown,
    MarkdownProps, Mentions, MentionsEvent, MentionsProps, TreeSelect, TreeSelectEvent,
    TreeSelectProps, Upload, UploadFile, UploadProps,
};
pub use feedback::{
    Alert, AlertEvent, AlertProps, FeedbackTone, Progress, ProgressProps, ProgressStatus, Result,
    ResultProps, Spin, SpinProps,
};
pub use form::{Form, FormItem, FormItemProps, FormLayout, FormProps};
pub use higher_layout::{
    AntdConfig, Col, ColProps, ConfigProvider, ConfigProviderProps, Content, ContentProps, Footer,
    FooterProps, Header, HeaderProps, Layout, LayoutProps, Row, RowAlign, RowJustify, RowProps,
    Sider, SiderProps, Splitter, SplitterPane, SplitterPaneProps, SplitterProps,
    StatisticCountdown, StatisticCountdownProps, Transfer, TransferItem, TransferProps,
    current_primary, primary_from_hex,
};
pub use imperative_notice::{
    MessageHost, MessageHostProps, NoticeOptions, NotificationHost, NotificationHostProps, message,
    notification,
};
pub use layout::{
    Card, CardProps, Divider, DividerProps, Space, SpaceAlign, SpaceDirection, SpaceProps,
    SpaceSize,
};
pub use layout_data::{
    Comment, CommentProps, Descriptions, DescriptionsItem, DescriptionsProps, Image, ImageProps,
    List, ListItem, ListProps, QRCode, QRCodeProps, Segmented, SegmentedEvent, SegmentedProps,
    Table, TableColumn, TableProps, TableRow, Timeline, TimelineItem, TimelineProps,
};
pub use navigation::{
    Drawer, DrawerEvent, DrawerPlacement, DrawerProps, Dropdown, DropdownProps, Menu, MenuEvent,
    MenuItem, MenuProps, Modal, ModalEvent, ModalProps, Pagination, PaginationEvent,
    PaginationProps, Popconfirm, PopconfirmEvent, PopconfirmProps,
};
pub use navigation_view::{
    Affix, AffixProps, Anchor, AnchorEvent, AnchorLink, AnchorProps, Breadcrumb, BreadcrumbItem,
    BreadcrumbProps, FloatButton, FloatButtonEvent, FloatButtonProps, Message, MessageProps,
    NoticeTone, Notification, NotificationEvent, NotificationProps, Skeleton, SkeletonProps,
    StepItem, Steps, StepsDirection, StepsProps, Tour, TourEvent, TourProps, TourStep, Watermark,
    WatermarkProps,
};
pub use numeric::{
    InputNumber, InputNumberEvent, InputNumberProps, Rate, RateEvent, RateProps, Slider,
    SliderEvent, SliderProps,
};
pub use overlay_data::{
    Calendar, CalendarEvent, CalendarProps, Carousel, CarouselEvent, CarouselProps,
};
pub use picker::{ColorPicker, ColorPickerEvent, ColorPickerProps};
pub use selection::{
    AutoComplete, AutoCompleteEvent, AutoCompleteProps, Radio, RadioDirection, RadioEvent,
    RadioGroup, RadioGroupProps, RadioProps, Select, SelectEvent, SelectProps,
};
pub use tokens as theme;
pub use typography::{
    Paragraph, ParagraphProps, Text, TextProps, TextTone, Title, TitleLevel, TitleProps,
};

use nsh_core::prelude::*;

#[native_module("nsh-antd")]
fn native(registry: &mut Registry) {
    // General
    registry.register::<Button>();
    // Typography
    registry.register::<Text>();
    registry.register::<Title>();
    registry.register::<Paragraph>();
    // Layout
    registry.register::<Space>();
    registry.register::<Divider>();
    registry.register::<Card>();
    // Data display
    registry.register::<Badge>();
    registry.register::<Tag>();
    registry.register::<Empty>();
    registry.register::<Statistic>();
    // Data display (batch 3)
    registry.register::<Avatar>();
    registry.register::<AvatarGroup>();
    registry.register::<Tabs>();
    registry.register::<Tab>();
    registry.register::<Collapse>();
    registry.register::<display_data::CollapseItem>();
    registry.register::<Tooltip>();
    registry.register::<Popover>();
    registry.register::<Tree>();
    registry.register::<Calendar>();
    registry.register::<Carousel>();
    registry.register::<Table>();
    registry.register::<Descriptions>();
    registry.register::<List>();
    registry.register::<Timeline>();
    registry.register::<Comment>();
    registry.register::<Segmented>();
    registry.register::<QRCode>();
    registry.register::<Image>();
    // Data entry (batch 1)
    registry.register::<Input>();
    registry.register::<TextArea>();
    registry.register::<Checkbox>();
    registry.register::<Switch>();
    // Data entry (batch 2)
    registry.register::<Radio>();
    registry.register::<RadioGroup>();
    registry.register::<Select>();
    registry.register::<AutoComplete>();
    registry.register::<InputNumber>();
    registry.register::<Slider>();
    registry.register::<Rate>();
    registry.register::<DatePicker>();
    registry.register::<TimePicker>();
    registry.register::<ColorPicker>();
    // Form
    registry.register::<Form>();
    registry.register::<FormItem>();
    // Feedback
    registry.register::<Alert>();
    registry.register::<Progress>();
    registry.register::<Spin>();
    registry.register::<Result>();
    // Navigation & feedback (batch 4) - base behavior
    registry.register::<Menu>();
    registry.register::<Dropdown>();
    registry.register::<Drawer>();
    registry.register::<Modal>();
    registry.register::<Popconfirm>();
    registry.register::<Pagination>();
    // Navigation & feedback (batch 4) - pure views
    registry.register::<Breadcrumb>();
    registry.register::<Steps>();
    registry.register::<Skeleton>();
    registry.register::<Message>();
    registry.register::<Notification>();
    registry.register::<Anchor>();
    registry.register::<Watermark>();
    registry.register::<Affix>();
    registry.register::<FloatButton>();
    registry.register::<Tour>();
    // Batch 5 - higher layout & ecosystem
    registry.register::<ConfigProvider>();
    registry.register::<Row>();
    registry.register::<Col>();
    registry.register::<Layout>();
    registry.register::<Header>();
    registry.register::<Sider>();
    registry.register::<Content>();
    registry.register::<Footer>();
    registry.register::<Splitter>();
    registry.register::<SplitterPane>();
    registry.register::<Transfer>();
    registry.register::<StatisticCountdown>();
    registry.register::<Cascader>();
    registry.register::<TreeSelect>();
    registry.register::<Mentions>();
    registry.register::<Upload>();
    registry.register::<Flex>();
    registry.register::<Markdown>();
    registry.register::<Chart>();
    registry.register::<CodeBlock>();
    registry.register::<DataGrid>();
    registry.register::<nsh_base::DataTable>();
    // Interactive charts: nsh/base's plot family (Line/Area/Bar/Pie/...).
    registry
        .register::<nsh_base::plot::Plot>()
        .register::<nsh_base::plot::Line>()
        .register::<nsh_base::plot::Area>()
        .register::<nsh_base::plot::Bar>()
        .register::<nsh_base::plot::Rule>()
        .register::<nsh_base::plot::Dot>()
        .register::<nsh_base::plot::Cell>()
        .register::<nsh_base::plot::Grid>()
        .register::<nsh_base::plot::Pie>()
        .register::<nsh_base::plot::Arc>()
        .register::<nsh_base::plot::RadialLine>()
        .register::<nsh_base::plot::RadialGrid>()
        .register::<nsh_base::plot::PlotAxis>()
        .register::<nsh_base::plot::PlotLabel>()
        .register::<nsh_base::plot::Sankey>()
        .register::<nsh_base::plot::Treemap>();
    // Imperative notices: command modules + their render hosts
    registry.module::<message>();
    registry.module::<notification>();
    registry.register::<MessageHost>();
    registry.register::<NotificationHost>();
}
