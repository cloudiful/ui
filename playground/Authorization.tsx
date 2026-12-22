import { useState } from 'react';
import { useTable } from '@tanstack/react-table';
import { AuthorizedApps, ClientIdentity, ConsentPage, PermissionList, PermissionOption } from '@cloudiful/ui/auth';
import { Badge, Button, Input } from '@cloudiful/ui/controls';
import { EmptyState } from '@cloudiful/ui/feedback';
import { DataTableView } from '@cloudiful/ui/table';

const client = { name: '报销助手', host: 'expenses.example.org' };

export function ConsentPreview() {
  const [selected, setSelected] = useState<string[]>([]);
  const [pending, setPending] = useState<'approve' | 'deny' | null>(null);
  const [failed, setFailed] = useState(false);
  const services = location.search === '?services';
  function decide(action: 'approve' | 'deny') {
    if (pending) return;
    setPending(action);
    setFailed(false);
    window.setTimeout(() => {
      setPending(null);
      setFailed(true);
    }, 1200);
  }
  function option(label: string, destructive = false) {
    return <PermissionOption checked={selected.includes(label)} destructive={destructive}
      onChange={event => setSelected(event.target.checked ? [...selected, label] : selected.filter(item => item !== label))}>
      {label}
    </PermissionOption>;
  }
  return <ConsentPage heading="授权访问费用中心" client={{ ...client, badge: <Badge tone="warning">未验证</Badge> }}
    account="徐禾 · 授权有效期 30 天" redirectLabel="回调地址：" redirectUri="https://expenses.example.org/oauth/desktop/integrations/expense-reports/callback"
    notice="应用名称由客户端提供，请核对回调地址。" status={`已选 ${selected.length} 项`}
    details={<details><summary>技术详情</summary>资源：https://finance.example.org/mcp</details>}
    error={failed ? '提交失败，请重试。' : null} pending={pending} approveDisabled={!selected.length}
    approveLabel="允许访问" denyLabel="拒绝" onApprove={() => decide('approve')} onDeny={() => decide('deny')}>
    {services ? <PermissionList legend="服务与工具">
      <details open><summary>费用服务</summary>{option('查询报销单')}{option('提交报销单', true)}</details>
      <details><summary>审批服务</summary>{option('查看审批进度')}</details>
    </PermissionList> : <PermissionList legend="权限范围">
      {option('查看费用申请')}{option('读取审批记录')}{option('撤回费用申请', true)}
    </PermissionList>}
  </ConsentPage>;
}

export function AppsPreview() {
  const [query, setQuery] = useState('');
  const table = useTable({
    features: {},
    data: [client].filter(item => item.name.includes(query.trim())),
    columns: [
      { accessorKey: 'name', header: '应用', cell: ({ row }) => <ClientIdentity {...row.original} /> },
      { id: 'scope', header: '权限', cell: () => '读取审批记录' },
    ],
  });
  return <AuthorizedApps label="已授权应用"
    filters={<Input type="search" aria-label="搜索应用" placeholder="搜索应用" value={query} onChange={event => setQuery(event.target.value)} />}
    actions={<Button variant="outline" onClick={() => location.assign('/authorize')}>预览授权页</Button>}>
    <DataTableView label="应用列表" table={table} emptyContent={<EmptyState>没有匹配的应用</EmptyState>} />
  </AuthorizedApps>;
}
