import { mount, signal, View } from "nsh";
import {
  Affix,
  Alert,
  Anchor,
  AutoComplete,
  Avatar,
  Badge,
  Bar,
  Breadcrumb,
  Button,
  Calendar,
  Card,
  Carousel,
  Cascader,
  Chart,
  Checkbox,
  CodeBlock,
  Collapse,
  Col,
  ColorPicker,
  Comment,
  ConfigProvider,
  Content,
  DataGrid,
  DataTable,
  DatePicker,
  Drawer,
  Descriptions,
  Divider,
  Dropdown,
  Empty,
  FloatButton,
  Flex,
  Footer,
  Form,
  FormItem,
  Header,
  Image,
  Input,
  InputNumber,
  Layout,
  Line,
  List,
  Markdown,
  Mentions,
  Menu,
  Message,
  MessageHost,
  Modal,
  Notification,
  NotificationHost,
  message,
  notification,
  Pagination,
  Paragraph,
  Pie,
  Plot,
  Popconfirm,
  Popover,
  Progress,
  QRCode,
  Radio,
  RadioGroup,
  Rate,
  Result,
  Row,
  Segmented,
  Select,
  Sider,
  Skeleton,
  Slider,
  Space,
  Splitter,
  SplitterPane,
  Statistic,
  StatisticCountdown,
  Steps,
  Spin,
  Switch,
  Tab,
  Table,
  Tabs,
  Tag,
  Text,
  TextArea,
  TimePicker,
  Timeline,
  Title,
  Tooltip,
  Tour,
  Transfer,
  Tree,
  TreeSelect,
  Upload,
  Watermark,
} from "nsh-antd";

const options = [
  { value: "apple", title: "Apple" },
  { value: "pear", title: "Pear" },
  { value: "orange", title: "Orange" },
];

const tableColumns = [
  { title: "Name", dataIndex: "name", width: 160 },
  { title: "Age", dataIndex: "age", width: 80 },
  { title: "City", dataIndex: "city", width: 160 },
];
const tableData = [
  { key: "1", values: ["John Brown", "32", "New York"] },
  { key: "2", values: ["Jim Green", "42", "London"] },
];
const descriptions = [
  { label: "Name", value: "John Brown" },
  { label: "Age", value: "32" },
  { label: "City", value: "New York" },
];
const treeData = [
  {
    key: "parent",
    title: "Parent",
    children: [
      { key: "child1", title: "Child 1", children: [] },
      { key: "child2", title: "Child 2", children: [] },
    ],
  },
];
const menuItems = [
  { key: "profile", label: "Profile" },
  { key: "settings", label: "Settings" },
  { key: "logout", label: "Log out", danger: true },
];
const breadcrumbItems = [
  { title: "Home" },
  { title: "Components" },
  { title: "Breadcrumb" },
];
const stepItems = [
  { title: "Finished", description: "Step 1 done" },
  { title: "In Progress", description: "Step 2 running" },
  { title: "Waiting", description: "Step 3" },
];
const anchorLinks = [
  { key: "s1", title: "Section 1" },
  { key: "s2", title: "Section 2" },
  { key: "s3", title: "Section 3" },
];
const tourSteps = [
  { title: "Welcome", description: "First step of the tour." },
  { title: "Features", description: "Second step of the tour." },
];
// batch 5 data
const cascaderOptions = [
  {
    value: "zhejiang",
    label: "Zhejiang",
    children: [
      { value: "hangzhou", label: "Hangzhou", children: [] },
      { value: "ningbo", label: "Ningbo", children: [] },
    ],
  },
  {
    value: "jiangsu",
    label: "Jiangsu",
    children: [{ value: "nanjing", label: "Nanjing", children: [] }],
  },
];
const batch5Tree = [
  {
    key: "parent",
    title: "Parent",
    children: [
      { key: "child-1", title: "Child 1", children: [] },
      { key: "child-2", title: "Child 2", children: [] },
    ],
  },
];
const transferItems = [
  { key: "a", title: "Option A" },
  { key: "b", title: "Option B" },
  { key: "c", title: "Option C" },
];
const uploadFiles = [
  { name: "resume.pdf", status: "done" },
  { name: "photo.png", status: "uploading", percent: 45 },
];
const chartData = [
  { label: "Mon", value: 28 },
  { label: "Tue", value: 45 },
  { label: "Wed", value: 36 },
  { label: "Thu", value: 61 },
  { label: "Fri", value: 52 },
];
const gridColumns = ["Name", "Role", "Status"];
const virtualColumns = [
  { key: "id", title: "ID", width: 90 },
  { key: "name", title: "Name", width: 160 },
  { key: "score", title: "Score", width: 100 },
];
const virtualRows = Array.from({ length: 2000 }, (_, i) => ({
  id: i + 1,
  name: `Row ${i + 1}`,
  score: (i * 37) % 100,
}));
const gridRows = [
  ["Ada Lovelace", "Engineer", "Active"],
  ["Grace Hopper", "Admiral", "Active"],
];

function App() {
  const checked = signal(false);
  const enabled = signal(true);
  const text = signal("");
  const fruit = signal<string | null>("apple");
  const count = signal<number | null>(5);
  const scale = signal<number | null>(40);
  const stars = signal(3);
  const date = signal<string | null>("2026-12-14");
  const time = signal<string | null>("09:30");
  const color = signal<string | null>("#1677ff");
  const radio = signal(true);

  return (
    <View class="flex-1 gap-6 p-8 bg-background overflow-auto">
      {/* Render targets for the imperative message and notification APIs */}
      <MessageHost />
      <NotificationHost />
      <View class="flex-col gap-2">
        <Title content="nsh-antd · Ant Design for Native Shell" level="h2" />
        <Paragraph content="Token 体系 + 四批 60+ 组件。交互与无障碍来自 nsh/base，视觉遵循 Ant Design 5。" />
      </View>

      <Divider label="Button" />
      <Space size="small">
        <Button label="Primary" variant="primary" onPress={() => {}} />
        <Button label="Default" onPress={() => {}} />
        <Button label="Dashed" variant="dashed" onPress={() => {}} />
        <Button label="Text" variant="text" onPress={() => {}} />
        <Button label="Link" variant="link" onPress={() => {}} />
        <Button label="Danger" variant="primary" danger onPress={() => {}} />
        <Button label="Disabled" disabled onPress={() => {}} />
      </Space>

      <Divider label="Imperative message / notification" />
      <View class="flex-col gap-2">
        <Space size="small">
          <Button label="Success" variant="primary" onPress={() => message.success("Saved successfully")} />
          <Button label="Info" onPress={() => message.info("Heads up")} />
          <Button label="Warning" onPress={() => message.open({ content: "Careful", tone: "warning", duration: 4000 })} />
          <Button label="Error" variant="primary" danger onPress={() => message.error("Something failed")} />
          <Button label="Clear messages" onPress={() => message.destroy()} />
        </Space>
        <Space size="small">
          <Button label="Notify" onPress={() => notification.open({ content: "New mail", description: "You have 1 unread message.", tone: "info" })} />
          <Button label="Notify success" onPress={() => notification.success("Uploaded")} />
          <Button label="Clear notifications" onPress={() => notification.destroy()} />
        </Space>
      </View>

      <Divider label="Typography" />
      <View class="flex-col gap-1">
        <Text content="Default text" />
        <Text content="Secondary text" tone="secondary" />
        <Text content="Danger text" tone="danger" strong />
        <Text content="Underlined code" code underline />
      </View>

      <Divider label="Data display" />
      <Space size="small">
        <Badge count="5"><Text content="Messages" /></Badge>
        <Tag label="Tag" color="blue" />
        <Tag label="Closable" color="green" closable />
        <Statistic title="Balance" value="128.50" suffix="¥" />
        <Empty description="No data" />
      </Space>

      <Divider label="Data entry · 第一批" />
      <Card title="Input / Checkbox / Switch" bordered>
        <View class="flex-col gap-3">
          <Input
            placeholder="Please input"
            value={text()}
            onChange={({ value }) => text.set(value)}
          />
          <TextArea placeholder="A few lines" />
          <Checkbox
            label="I agree"
            checked={checked()}
            onChange={({ checked: next }) => checked.set(next)}
          />
          <Switch
            checked={enabled()}
            label="Enabled"
            onChange={({ checked: next }) => enabled.set(next)}
          />
        </View>
      </Card>

      <Divider label="Data entry · 第二批" />
      <Card title="Radio / Select / AutoComplete" bordered>
        <View class="flex-col gap-3">
          <RadioGroup>
            <Radio label="Option A" checked={radio()} onChange={() => radio.set(true)} />
            <Radio label="Option B" checked={!radio()} onChange={() => radio.set(false)} />
          </RadioGroup>
          <Select
            options={options}
            value={fruit()}
            placeholder="Choose a fruit"
            onChange={({ value }) => fruit.set(value)}
          />
          <AutoComplete
            options={options}
            value={fruit()}
            placeholder="Type to search"
            onChange={({ value }) => fruit.set(value)}
          />
        </View>
      </Card>

      <Card title="InputNumber / Slider / Rate" bordered>
        <View class="flex-col gap-3">
          <InputNumber value={count()} min={0} max={100} onChange={({ value }) => count.set(value)} />
          <Slider value={scale()} showValue min={0} max={100} onChange={({ value }) => scale.set(value)} />
          <Rate value={stars()} onChange={({ value }) => stars.set(value)} />
        </View>
      </Card>

      <Card title="DatePicker / TimePicker / ColorPicker" bordered>
        <View class="flex-col gap-3">
          <DatePicker value={date()} onChange={({ value }) => date.set(value)} />
          <TimePicker value={time()} onChange={({ value }) => time.set(value)} />
          <ColorPicker value={color()} onChange={({ value }) => color.set(value)} />
        </View>
      </Card>

      <Card title="Form / Form.Item" bordered>
        <Form layout="vertical">
          <FormItem label="Account" required>
            <Input placeholder="Username" />
          </FormItem>
          <FormItem label="Fruit" help="Pick your favourite">
            <Select options={options} value={fruit()} onChange={({ value }) => fruit.set(value)} />
          </FormItem>
        </Form>
      </Card>

      <Divider label="Feedback" />
      <View class="flex-col gap-3">
        <Alert
          tone="info"
          message="Info"
          description="Something happened, but everything is fine."
        />
        <Alert tone="error" message="Error" description="Something went wrong." closable />
        <Progress percent={68} />
        <Spin tip="Loading" />
        <Result status="success" title="Done" subTitle="Everything completed." />
      </View>

      <Divider label="Data display · 第三批" />
      <Card title="Avatar / Tooltip / Popover" bordered>
        <View class="flex-row items-center gap-4">
          <Avatar name="Ada Lovelace" size={40} />
          <Tooltip title="A helpful hint" delay={100}>
            <Text content="Hover me" />
          </Tooltip>
          <Popover title="Title" trigger={<Text content="Click me" />}>
            <Text content="Popover content" />
          </Popover>
        </View>
      </Card>

      <Card title="Tabs / Segmented / Collapse" bordered>
        <View class="flex-col gap-3">
          <Tabs variant="line">
            <Tab label="Tab 1" selected />
            <Tab label="Tab 2" />
          </Tabs>
          <Segmented options={["Day", "Week", "Month"]} value={0} />
          <Collapse value={[]}>
            <Text content="Collapse content" />
          </Collapse>
        </View>
      </Card>

      <Card title="Table / Descriptions / List" bordered>
        <View class="flex-col gap-4">
          <Table columns={tableColumns} dataSource={tableData} bordered />
          <Descriptions items={descriptions} column={3} />
          <List
            dataSource={[
              { title: "List item 1", description: "Description 1" },
              { title: "List item 2", description: "Description 2" },
            ]}
            bordered
          />
        </View>
      </Card>

      <Card title="Timeline / Tree / Media" bordered>
        <View class="flex-col gap-4">
          <Timeline
            items={[
              { label: "Step 1" },
              { label: "Step 2" },
              { label: "Step 3" },
            ]}
          />
          <Tree treeData={treeData} />
          <View class="flex-row items-center gap-4">
            <QRCode value="https://nsh.dev" size={120} errorLevel="h" />
            <Comment author="John" content="A comment" />
            <Image src="asset:///placeholder.png" width={120} height={90} radius={6} />
          </View>
        </View>
      </Card>

      <Card title="Calendar / Carousel" bordered>
        <View class="flex-row gap-4">
          <Calendar value="2026-12-14" />
          <Carousel looping>
            <Text content="Slide 1" />
            <Text content="Slide 2" />
          </Carousel>
        </View>
      </Card>

      <Card title="Navigation (batch 4)" bordered>
        <View class="flex-col gap-4">
          <Breadcrumb items={breadcrumbItems} />
          <Steps items={stepItems} current={1} />
          <View class="flex-row gap-6 items-start">
            <Menu items={menuItems} />
            <Anchor links={anchorLinks} activeKey="s2" />
          </View>
          <Pagination page={2} total={10} />
        </View>
      </Card>

      <Card title="Feedback (batch 4)" bordered>
        <View class="flex-col gap-4">
          <Message content="Saved successfully" tone="success" />
          <Notification title="New message" description="You have 1 unread message." tone="info" />
          <Skeleton rows={3} avatar />
          <Popconfirm title="Delete this item?" trigger={<Button label="Delete" variant="primary" danger />} />
          <Dropdown items={menuItems} trigger={<Button label="More actions" />} />
          <Tour steps={tourSteps} current={0} />
          <Drawer open={false} title="Drawer title" placement="right">
            <Text content="Drawer content" />
          </Drawer>
          <Modal open={false} title="Modal title">
            <Text content="Modal content" />
          </Modal>
          <Watermark content="nsh-antd" opacity={0.06}>
            <Text content="Watermarked area" />
          </Watermark>
          <Affix offset={16}>
            <Button label="Affixed" />
          </Affix>
          <FloatButton label="+" />
        </View>
      </Card>

      <Card title="Layout & Grid (batch 5)" bordered>
        <ConfigProvider primary="#1677ff" size="middle">
          <View class="flex-col gap-4">
            <Row gutter={16} align="middle">
              <Col span={12}><Text content="Col 12" /></Col>
              <Col span={12}><Text content="Col 12" /></Col>
            </Row>
            <Flex direction="row" gap={8}>
              <Button label="Flex A" />
              <Button label="Flex B" />
            </Flex>
            <Layout>
              <Header><Text content="Header" /></Header>
              <Content><Text content="Content" /></Content>
              <Footer><Text content="Footer" /></Footer>
            </Layout>
            <Splitter>
              <SplitterPane size={120}><Text content="Left pane" /></SplitterPane>
              <SplitterPane><Text content="Right pane" /></SplitterPane>
            </Splitter>
            <Transfer dataSource={transferItems} targetKeys={["a"]} />
            <StatisticCountdown value="2027-01-01T00:00:00" title="New Year" />
          </View>
        </ConfigProvider>
      </Card>

      <Card title="Data entry & ecosystem (batch 5)" bordered>
        <View class="flex-col gap-4">
          <Cascader options={cascaderOptions} value={[]} />
          <TreeSelect treeData={batch5Tree} />
          <Mentions placeholder="Type @ to mention" options={["alice", "bob"]} />
          <Upload fileList={uploadFiles} />
          <Markdown content={"# Heading\nSome **bold** text."} />
          <CodeBlock code={"fn main() { println!(\"hi\"); }"} language="rust" />
          <Chart data={[3, 7, 5, 9]} labels={["Q1", "Q2", "Q3", "Q4"]} />
          <DataGrid columns={gridColumns} rows={gridRows} striped />
        </View>
      </Card>

      <Card title="Virtual table (2000 rows · nsh/base DataTable)" bordered>
        <Text content="Only the rows in view are built. Scroll, sort, select, resize and move columns." tone="secondary" />
        <View class="h-80">
          <DataTable
            columns={virtualColumns}
            data={virtualRows}
            stripe
            rowSelectable
          />
        </View>
      </Card>

      <Card title="Interactive charts (nsh/base plot)" bordered>
        <Text content="Data-driven marks with hover, motion and keyboard navigation." tone="secondary" />
        <View class="h-48">
          <Plot data={chartData} y="value" x="label">
            <Line dot />
          </Plot>
        </View>
        <View class="h-48">
          <Plot data={chartData} y="value" x="label">
            <Bar />
          </Plot>
        </View>
        <View class="h-48 w-64">
          <Plot data={chartData}>
            <Pie value="value" />
          </Plot>
        </View>
      </Card>
    </View>
  );
}

mount(App);
