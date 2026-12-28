import { useRef, useState } from 'react';
import { createRoot } from 'react-dom/client';
import { Bell, ListChecks, Settings } from 'lucide-react';
import {
  AppShell,
  Header,
  HeaderNav,
  HeaderPath,
  type HeaderPathItem,
  type HeaderPathProps,
} from '@cloudiful/ui';
import { Button, Input, Select, Switch } from '@cloudiful/ui/controls';
import { Alert } from '@cloudiful/ui/feedback';
import { SettingsCard, SettingsFieldRow, SettingsLayout } from '@cloudiful/ui/form';
import { Tabs, TabsContent, TabsList, TabsTrigger } from '@cloudiful/ui/tabs';
import { AppsPreview, ConsentPreview } from './Authorization';
import { ConfirmDialog, Sheet } from '@cloudiful/ui/overlay';
import { Requests } from './Requests';
import './preview.css';

const items = [
  { key: 'requests', label: '费用申请', href: '/', icon: <ListChecks size={18} /> },
  { key: 'alerts', label: '消息中心', href: '/alerts', icon: <Bell size={18} /> },
  { key: 'settings', label: '设置', href: '/settings', icon: <Settings size={18} /> },
];

function Preferences() {
  const [limit, setLimit] = useState('5000');
  const [enabled, setEnabled] = useState(true);
  const [frequency, setFrequency] = useState('立即通知');
  const invalid = !(Number(limit) > 0);
  return <Tabs defaultValue="notifications" className="preview-settings">
    <SettingsLayout>
    <TabsList aria-label="设置">
      <TabsTrigger value="notifications">通知设置</TabsTrigger>
      <TabsTrigger value="apps">已授权应用</TabsTrigger>
    </TabsList>
    <TabsContent value="notifications">
    <SettingsCard heading="大额申请提醒" icon={<Bell size={16} />}>
      <SettingsFieldRow label="接收通知" htmlFor="enabled"><Switch id="enabled" checked={enabled} onChange={event => setEnabled(event.target.checked)} /></SettingsFieldRow>
      <SettingsFieldRow label="提醒金额（元）" htmlFor="limit" errorId="error" error={invalid ? '请输入大于零的金额' : null}>
        {props => <Input {...props} type="number" value={limit} onChange={event => setLimit(event.target.value)} />}
      </SettingsFieldRow>
      <SettingsFieldRow label="发送频率" htmlFor="frequency">
        <Select id="frequency" value={frequency} onChange={event => setFrequency(event.target.value)}><option>立即通知</option><option>每日汇总</option></Select>
      </SettingsFieldRow>
    </SettingsCard>
    </TabsContent>
    <TabsContent value="apps"><AppsPreview /></TabsContent>
    </SettingsLayout>
  </Tabs>;
}

function Messages() {
  const [open, setOpen] = useState(false);
  const [pending, setPending] = useState(false);
  const [failed, setFailed] = useState(false);
  const trigger = useRef<HTMLButtonElement>(null);
  return <>
    <Alert density="compact" tone="warning" action={<Button ref={trigger} variant="outline" onClick={() => setOpen(true)}>重新发送</Button>}>有 2 条审批提醒未送达</Alert>
    <Alert density="compact" tone="success">本周费用汇总已生成</Alert>
    <ConfirmDialog title="重新发送审批提醒？" open={open} pending={pending} cancelLabel="取消" confirmLabel="发送"
      onCloseAutoFocus={event => { event.preventDefault(); trigger.current?.focus(); }}
      onOpenChange={value => { setOpen(value); setFailed(false); }} onConfirm={() => {
        if (pending) return;
        setPending(true);
        setFailed(false);
        window.setTimeout(() => { setPending(false); setFailed(true); }, 1600);
      }}>
      {failed ? <Alert tone="danger">发送失败，请检查通知渠道后重试</Alert> : '将向两位审批人各发送一次提醒。'}
    </ConfirmDialog>
  </>;
}

function Preview() {
  const page = items.find(item => item.href === location.pathname) ?? items[0];
  const [open, setOpen] = useState(false);
  const [detail, setDetail] = useState(false);
  const help = useRef<HTMLElement | null>(null);
  const headerDemo = new URLSearchParams(location.search).get('header');
  const detailTitle =
    '测试环境云资源续费（含华东区域数据库备份、跨区容灾演练及下一季度性能压测临时扩容费用，按研发与测试团队实际用量分摊）';
  const home: HeaderPathItem =
    headerDemo === 'unsafe'
      ? { key: 'home', label: '费用中心', href: 'javascript:alert(1)' }
      : { key: 'home', label: '费用中心', href: '/' };
  const pathItems: HeaderPathItem[] =
    page.key === 'requests'
      ? detail
        ? [
            home,
            {
              key: 'requests',
              label: '费用申请',
              onSelect: () => setDetail(false),
            },
            { key: 'detail', label: detailTitle },
          ]
        : [home, { key: 'requests', label: '费用申请' }]
      : page.key === 'alerts'
        ? [
            home,
            { key: 'messages', label: '消息中心' },
            { key: 'approvals', label: '审批提醒' },
            { key: 'unread', label: '未送达提醒' },
          ]
        : [home, { key: 'settings', label: '设置' }];
  const path: HeaderPathProps | undefined =
    headerDemo === 'empty'
      ? { label: '面包屑', items: [] }
      : headerDemo === 'title'
        ? undefined
        : { label: '面包屑', items: pathItems };
  const title = (
    <span role="heading" aria-level={1}>
      {detail ? detailTitle : page.label}
    </span>
  );
  const actionItems = [
    ...(page.key === 'requests' && !detail
      ? [{ key: 'detail', label: '打开详情', onSelect: () => setDetail(true) }]
      : []),
    {
      key: 'help',
      label: '审批规则',
      onSelect: () => {
        help.current = document.activeElement as HTMLElement;
        setOpen(true);
      },
    },
  ];
  const header =
    headerDemo === 'direct' ? (
      <HeaderPath label="面包屑" items={pathItems} />
    ) : (
      <Header
        title={title}
        path={path}
        actions={<HeaderNav label="页面操作" items={actionItems} />}
      />
    );
  return (
    <AppShell
      items={items}
      pathname={page.href}
      brand="费用中心"
      locale="zh-CN"
      labels={{
        open: '打开导航',
        close: '关闭导航',
        nav: '主导航',
        collapse: '收起',
        expand: '展开',
        skip: '跳到正文',
      }}
      header={header}
    >
      {page.key === 'requests' ? (
        <>
          <div hidden={detail} style={{ height: '100%' }}>
            <Requests />
          </div>
          {detail && (
            <section className="preview-screen">
              <Alert density="compact" tone="info">
                研发部 · 林川 · ¥12,800.00 · 复核中
              </Alert>
            </section>
          )}
        </>
      ) : (
      <section className="preview-screen">{page.key === 'settings' ? <Preferences /> : <Messages />}</section>
      )}
    <Sheet title="审批规则" open={open} onOpenChange={setOpen} closeLabel="关闭" onCloseAutoFocus={event => { event.preventDefault(); help.current?.focus(); }}>
      单笔费用达到 10,000 元时，部门审批通过后还需财务复核。
    </Sheet>
    </AppShell>
  );
}

createRoot(document.getElementById('root')!).render(location.pathname === '/authorize' ? <ConsentPreview /> : <Preview />);
