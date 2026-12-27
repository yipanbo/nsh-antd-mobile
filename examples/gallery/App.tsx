import { mount, Scroll, signal, Text, View } from "nsh";
import {
  ActionSheet,
  Avatar,
  Badge,
  Button,
  ButtonGroup,
  Card,
  Checkbox,
  CheckList,
  Collapse,
  CollapsePanel,
  DatePicker,
  dialog,
  DialogHost,
  Divider,
  DotLoading,
  Ellipsis,
  Empty,
  ErrorBlock,
  Footer,
  Form,
  FormItem,
  Grid,
  GridItem,
  ImageUploader,
  List,
  ListItem,
  NavBar,
  NoticeBar,
  PageIndicator,
  Popover,
  Popup,
  PasscodeInput,
  ProgressBar,
  ProgressCircle,
  Radio,
  Rate,
  Result,
  SafeArea,
  SearchBar,
  Segmented,
  Selector,
  Slider,
  Skeleton,
  Space,
  SpinLoading,
  Stepper,
  Steps,
  Swiper,
  Switch,
  TabBar,
  Tabs,
  Tag,
  TextArea,
  TimePicker,
  toast,
  ToastHost,
  WaterMark,
} from "nsh-antd-mobile";

export default function App() {
  const page = signal("list");
  const checked = signal(true);
  const switchOn = signal(false);
  const stepper = signal(1);
  const slider = signal(40);
  const rate = signal(3);
  const search = signal("");
  const note = signal("");
  const segmented = signal("day");
  const popup = signal(false);
  const sheet = signal(false);
  const dateOpen = signal(false);
  const timeOpen = signal(false);
  const date = signal("2026-12-27");
  const time = signal("09:30");
  const checkedKeys = signal(["a"]);
  const country = signal(["cn"]);

  const listItems = [
    { key: "a", title: "第一项", description: "描述文字", disabled: false },
    { key: "b", title: "第二项", description: "描述文字", disabled: false },
    { key: "c", title: "不可选", description: "", disabled: true },
  ];

  const tabs = [
    { key: "list", title: "列表" },
    { key: "form", title: "表单" },
    { key: "feedback", title: "反馈" },
  ];

  const tabBar = [
    { key: "list", title: "组件", icon: "◫" },
    { key: "form", title: "表单", icon: "▤", badge: "2" },
    { key: "feedback", title: "反馈", icon: "☺" },
  ];

  const sheetActions = [
    { key: "copy", text: "复制", bold: false, danger: false, disabled: false },
    { key: "delete", text: "删除", bold: false, danger: true, disabled: false },
  ];

  const selectorOptions = [
    { value: "cn", label: "中国" },
    { value: "us", label: "美国" },
    { value: "jp", label: "日本" },
  ];

  const popoverActions = [
    { key: "edit", text: "编辑", disabled: false },
    { key: "share", text: "分享", disabled: false },
  ];

  const images = [
    "https://images.unsplash.com/photo-1500530855697-b586d89ba3ee?w=800",
    "https://images.unsplash.com/photo-1498050108023-c5249f4df085?w=800",
  ];

  return (
    <View class="h-full flex-col bg-[#f5f5f5]">
      <NavBar title="nsh-antd-mobile" right="更多" onBack={() => {}} />

      <Scroll class="flex-1">
        <NoticeBar content="按 ant-design-mobile v5.43 规范实现，浅色与深色同源。" color="info" />

        <Tabs items={tabs} activeKey={page()} onChange={({ key }) => page.set(key)} />

        {page() === "list" ? (
          <View class="flex-col gap-3 py-3">
            <Divider content="Button" contentPosition="left" />
            <View class="px-3">
              <ButtonGroup>
                <Button color="primary" fill="solid" label="主要" onPress={() => toast.success("已保存")} />
                <Button color="default" fill="outline" label="次要" onPress={() => {}} />
                <Button color="danger" fill="solid" label="危险" onPress={() => dialog.alert("已删除")} />
                <Button label="加载中" loading onPress={() => {}} />
              </ButtonGroup>
            </View>
            <View class="px-3 flex-col gap-2">
              <Button block color="primary" fill="solid" size="large" label="块级大按钮" onPress={() => {}} />
              <Button block fill="outline" shape="rounded" label="圆角按钮" onPress={() => {}} />
              <Button block disabled label="禁用" onPress={() => {}} />
            </View>

            <Divider content="Grid" contentPosition="left" />
            <Grid columns={4} gap={8}>
              <GridItem span={1}>
                <View class="items-center py-2">
                  <Avatar name="张三" size={44} />
                  <View class="text-xs mt-1"><Text>头像</Text></View>
                </View>
              </GridItem>
              <GridItem span={1}>
                <View class="items-center py-2">
                  <Badge content="9">
                    <View class="w-10 h-10 rounded bg-[#e7f1ff]" />
                  </Badge>
                  <View class="text-xs mt-1"><Text>徽标</Text></View>
                </View>
              </GridItem>
              <GridItem span={1}>
                <View class="items-center py-2">
                  <ProgressCircle percent={66} size={50} />
                  <View class="text-xs mt-1"><Text>环形</Text></View>
                </View>
              </GridItem>
              <GridItem span={1}>
                <View class="items-center py-2">
                  <SpinLoading size={32} />
                  <View class="text-xs mt-1"><Text>加载</Text></View>
                </View>
              </GridItem>
            </Grid>

            <Divider content="List" contentPosition="left" />
            <List header="卡片列表" mode="card">
              <ListItem title="标题" description="描述" arrow extra="额外" onPress={() => {}}>
                <Tag color="primary"><Text>标签</Text></Tag>
              </ListItem>
              <ListItem title="含前缀" prefix={<View class="w-6 h-6 rounded bg-[#f5f5f5]" />} arrow />
              <ListItem title="禁用项" description="不可点击" disabled />
            </List>

            <List header="选择列表" mode="card">
              <CheckList items={listItems} value={checkedKeys()} onChange={({ value }) => checkedKeys.set(value)} />
            </List>

            <Divider content="Data display" contentPosition="left" />
            <View class="px-3 flex-col gap-3">
              <Card title="卡片标题" extra="更多">
                <View class="text-sm text-[#666666]"><Text>卡片内容，8pt 圆角、12pt 内边距。</Text></View>
              </Card>
              <Space gap={8}>
                <Tag color="primary" fill="solid"><Text>主色</Text></Tag>
                <Tag color="success"><Text>成功</Text></Tag>
                <Tag color="warning"><Text>警告</Text></Tag>
                <Tag color="danger" round><Text>危险</Text></Tag>
              </Space>
              <ProgressBar percent={60} />
              <Skeleton title={true} rows={2} />
              <View class="flex-row items-center gap-2">
                <DotLoading />
                <Ellipsis content="这是一段会被截断的很长很长的说明文字，用来演示省略号行为。" rows={1} />
              </View>
              <Swiper images={images} height={140} index={0} onChange={() => {}} />
              <PageIndicator total={3} current={1} />
              <Empty description="暂无数据" />
              <ErrorBlock status="disconnected" title="网络断开" description="请检查网络后重试" />
            </View>
          </View>
        ) : null}

        {page() === "form" ? (
          <View class="flex-col gap-3 py-3">
            <Divider content="Form" contentPosition="left" />
            <List header="输入" mode="card">
              <ListItem title="搜索">
                <SearchBar value={search()} placeholder="搜索组件" showCancel onChange={({ value }) => search.set(value)} />
              </ListItem>
              <ListItem title="姓名">
                <TextArea value={note()} placeholder="多行输入" rows={3} maxLength={100} onChange={({ value }) => note.set(value)} />
              </ListItem>
            </List>

            <Form layout="horizontal">
              <FormItem label="国家" required>
                <Selector options={selectorOptions} value={country()} onChange={({ value }) => country.set(value)} />
              </FormItem>
              <FormItem label="日期">
                <Button size="small" fill="outline" label={date()} onPress={() => dateOpen.set(true)} />
              </FormItem>
              <FormItem label="时间">
                <Button size="small" fill="outline" label={time()} onPress={() => timeOpen.set(true)} />
              </FormItem>
            </Form>

            <List header="选择" mode="card">
              <ListItem title="开关">
                <Switch checked={switchOn()} onChange={({ checked: next }) => switchOn.set(next)} />
              </ListItem>
              <ListItem title="复选框">
                <Checkbox checked={checked()} onChange={({ checked: next }) => checked.set(next)} />
              </ListItem>
              <ListItem title="单选框">
                <Radio checked={true} onChange={() => {}} />
              </ListItem>
              <ListItem title="步进器">
                <Stepper value={stepper()} min={0} max={9} onChange={({ value }) => stepper.set(value ?? 0)} />
              </ListItem>
              <ListItem title="滑块">
                <Slider value={slider()} min={0} max={100} onChange={({ value }) => slider.set(value)} />
              </ListItem>
              <ListItem title="评分">
                <Rate value={rate()} onChange={({ value }) => rate.set(value)} />
              </ListItem>
            </List>

            <View class="px-3">
              <Segmented
                options={[
                  { value: "day", label: "日" },
                  { value: "week", label: "周" },
                  { value: "month", label: "月" },
                ]}
                value={segmented()}
                onChange={({ value }) => segmented.set(value)}
              />
            </View>

            <Divider content="Collapse & Steps" contentPosition="left" />
            <View class="px-3">
              <Collapse>
                <CollapsePanel title="折叠面板一" expanded={true}>
                  <View class="text-sm"><Text>面板内容</Text></View>
                </CollapsePanel>
                <CollapsePanel title="折叠面板二">
                  <View class="text-sm"><Text>面板内容</Text></View>
                </CollapsePanel>
              </Collapse>
            </View>
            <View class="px-3">
              <Steps current={1} items={[{ title: "填写" }, { title: "确认", description: "进行中" }, { title: "完成" }]} />
            </View>
          </View>
        ) : null}

        {page() === "feedback" ? (
          <View class="flex-col gap-3 py-3">
            <Divider content="Feedback" contentPosition="left" />
            <View class="px-3 flex-col gap-2">
              <Button block color="primary" label="Toast 成功" onPress={() => toast.success("操作成功")} />
              <Button block fill="outline" label="Toast 失败" onPress={() => toast.fail("操作失败")} />
              <Button block fill="outline" label="Dialog 确认" onPress={() => dialog.confirm("确定删除这条记录？")} />
              <Button block fill="outline" label="Popup" onPress={() => popup.set(true)} />
              <Button block fill="outline" label="ActionSheet" onPress={() => sheet.set(true)} />
            </View>

            <Divider content="Result" contentPosition="left" />
            <Result status="success" title="提交成功" description="我们会在 1 个工作日内处理" />

            <Divider content="Popover" contentPosition="left" />
            <View class="px-3">
              <Popover actions={popoverActions} visible={false} onSelect={() => {}} onToggle={() => {}}>
                <Button fill="outline" label="点击查看" onPress={() => {}} />
              </Popover>
            </View>

            <Divider content="Keyboard" contentPosition="left" />
            <View class="px-3">
              <PasscodeInput length={6} value="123" />
            </View>

            <Divider content="ImageUploader" contentPosition="left" />
            <View class="px-3">
              <ImageUploader files={[]} maxCount={3} onUpload={() => {}} onRemove={() => {}} />
            </View>

            <Divider content="WaterMark & Footer" contentPosition="left" />
            <WaterMark content="nsh-antd-mobile">
              <View class="h-24 items-center justify-center">
                <View class="text-sm text-[#999999]"><Text>水印容器</Text></View>
              </View>
            </WaterMark>
            <Footer label="nsh-antd-mobile" content="MIT · yipanbo" />
          </View>
        ) : null}
        <SafeArea position="bottom" />
      </Scroll>

      <TabBar items={tabBar} activeKey={page()} safeArea={true} onChange={({ key }) => page.set(key)} />

      <Popup visible={popup()} position="bottom" radius={8} closable={true} onVisibleChange={({ visible }) => popup.set(visible)} onClose={() => popup.set(false)}>
        <View class="p-4">
          <View class="text-base mb-2"><Text>底部弹出层</Text></View>
          <Button block color="primary" label="关闭" onPress={() => popup.set(false)} />
        </View>
      </Popup>

      <ActionSheet
        visible={sheet()}
        extra="请选择操作"
        actions={sheetActions}
        onSelect={({ key }) => {
          sheet.set(false);
          toast.show(key === "copy" ? "已复制" : "已删除");
        }}
        onVisibleChange={({ visible }) => sheet.set(visible)}
        onCancel={() => sheet.set(false)}
      />

      <DatePicker
        visible={dateOpen()}
        value={date()}
        title="选择日期"
        onConfirm={({ value }) => {
          date.set(value);
          dateOpen.set(false);
        }}
        onCancel={() => dateOpen.set(false)}
        onVisibleChange={({ visible }) => dateOpen.set(visible)}
      />
      <TimePicker
        visible={timeOpen()}
        value={time()}
        title="选择时间"
        onConfirm={({ value }) => {
          time.set(value);
          timeOpen.set(false);
        }}
        onCancel={() => timeOpen.set(false)}
        onVisibleChange={({ visible }) => timeOpen.set(visible)}
      />

      <DialogHost />
      <ToastHost />
    </View>
  );
}

mount(App);
