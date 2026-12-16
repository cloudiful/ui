import { useRef, useState } from 'react';
import { createRoot } from 'react-dom/client';
import { Bell, ListChecks, Settings } from 'lucide-react';
import { AppShell, Header, HeaderNav } from '@cloudiful/ui';
import { Button, Input, Select, Switch } from '@cloudiful/ui/controls';
import { Alert } from '@cloudiful/ui/feedback';
import { FormField, SettingsSection } from '@cloudiful/ui/form';
import { ConfirmDialog, Sheet } from '@cloudiful/ui/overlay';
import { Requests } from './Requests';
import './preview.css';

const items = [
  { key: 'requests', label: '费用申请', href: '/', icon: <ListChecks size={18} /> },
  { key: 'alerts', label: '消息中心', href: '/alerts', icon: <Bell size={18} /> },
  { key: 'settings', label: '通知设置', href: '/settings', icon: <Settings size={18} /> },
];

function Preferences() {
  const [limit, setLimit] = useState('5000');
  const invalid = !(Number(limit) > 0);
  return <form onSubmit={event => event.preventDefault()}>
    <SettingsSection heading="大额申请提醒">
      <FormField layout="row" label="接收通知" htmlFor="enabled"><Switch id="enabled" defaultChecked /></FormField>
      <FormField label="提醒金额（元）" htmlFor="limit" errorId="error" error={invalid ? '请输入大于零的金额' : null}>
        <Input id="limit" type="number" value={limit} aria-invalid={invalid} aria-describedby={invalid ? 'error' : undefined} onChange={event => setLimit(event.target.value)} />
      </FormField>
      <FormField label="发送频率" htmlFor="frequency">
        <Select id="frequency"><option>立即通知</option><option>每日汇总</option></Select>
      </FormField>
    </SettingsSection>
  </form>;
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
  const help = useRef<HTMLElement | null>(null);
  return <AppShell items={items} pathname={page.href} brand="费用中心" locale="zh-CN"
    labels={{ open: '打开导航', close: '关闭导航', nav: '主导航', collapse: '收起', expand: '展开', skip: '跳到正文' }}
    header={<Header
      title={<span role="heading" aria-level={1}>{page.label}</span>}
      actions={<HeaderNav label="帮助" items={[{ key: 'help', label: '审批规则', onSelect: () => {
        help.current = document.activeElement as HTMLElement;
        setOpen(true);
      } }]} />}
    />}>
    <section className="preview-screen">
      {page.key === 'requests' ? <Requests /> : page.key === 'settings' ? <Preferences /> : <Messages />}
    </section>
    <Sheet title="审批规则" open={open} onOpenChange={setOpen} closeLabel="关闭" onCloseAutoFocus={event => { event.preventDefault(); help.current?.focus(); }}>
      单笔费用达到 10,000 元时，部门审批通过后还需财务复核。
    </Sheet>
  </AppShell>;
}

createRoot(document.getElementById('root')!).render(<Preview />);
