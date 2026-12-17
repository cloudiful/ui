import { useState } from 'react';
import { RotateCcw } from 'lucide-react';
import { useTable } from '@tanstack/react-table';
import { Badge, Button, Input, Select } from '@cloudiful/ui/controls';
import { EmptyState } from '@cloudiful/ui/feedback';
import { FilterBar } from '@cloudiful/ui/filter';
import { DataTableView, ExpandableText, ListLayout, TablePagination } from '@cloudiful/ui/table';
import { Dialog, Sheet } from '@cloudiful/ui/overlay';
import {
  ContextMenu, ContextMenuContent, ContextMenuItem, ContextMenuPortal, RowContextMenuTrigger,
  DropdownMenu, DropdownMenuContent, DropdownMenuItem, DropdownMenuPortal, DropdownMenuTrigger, MenuTriggerButton,
} from '@cloudiful/ui/menu';

const tones = { 待审批: 'warning', 复核中: 'info', 已通过: 'success', 已退回: 'danger' } as const;
const amounts = new Intl.NumberFormat('zh-CN', { minimumFractionDigits: 2 });
const requests = [
  ['杭州客户现场调研', '产品组', '徐禾', 2640, '待审批'],
  ['测试环境云资源续费（含华东区域数据库备份、跨区容灾演练及下一季度性能压测临时扩容费用，按研发与测试团队实际用量分摊）', '研发部', '林川', 12800, '复核中'],
  ['冬季招聘会物料', '人事部', '方晴', 865.5, '已通过'],
  ['华南渠道季度交流会', '销售部', '陆宁', 6320, '待审批'],
  ['会议室设备维修', '行政部', '许文', 980, '已退回'],
  ['设计协作工具年费', '产品组', '江青', 3280, '已通过'],
  ['苏州分站网络改造', '研发部', '林川', 18670, '复核中'],
  ['年末盘点交通补贴', '财务部', '陈夏', 426.8, '已通过'],
  ['新品手册印刷', '销售部', '陆宁', 3150, '待审批'],
  ['办公区保洁服务', '行政部', '许文', 4800, '已通过'],
  ['研发培训课程', '研发部', '林川', 5900, '待审批'],
  ['客户回访差旅', '销售部', '陆宁', 2330, '已通过'],
] as const;
const records = requests.map(([title, team, name, amount, status], i) => ({
  id: `FY-${2612086 - i}`, title, team, name, amount: amounts.format(amount), status, date: `12-${16 - Math.floor(i / 2)}`,
}));
type Expense = typeof records[number];

function Actions({ item, show }: { item: Expense; show: () => void }) {
  return <DropdownMenu>
    <DropdownMenuTrigger asChild><MenuTriggerButton id={item.id} aria-label={`${item.title}操作`} /></DropdownMenuTrigger>
    <DropdownMenuPortal><DropdownMenuContent align="end">
      <DropdownMenuItem onSelect={show}>查看详情</DropdownMenuItem>
    </DropdownMenuContent></DropdownMenuPortal>
  </DropdownMenu>;
}

export function Requests() {
  const [query, setQuery] = useState('');
  const [status, setStatus] = useState('');
  const [expanded, setExpanded] = useState(false);
  const [page, setPage] = useState(0);
  const [size, setSize] = useState(10);
  const [selected, select] = useState<Expense>();
  const reset = () => { setQuery(''); setStatus(''); setPage(0); };
  const filtered = records.filter(item => (!status || item.status === status) &&
    [item.title, item.name, item.id].some(value => value.toLowerCase().includes(query.trim().toLowerCase())));
  const table = useTable({
    features: {},
    data: filtered.slice(page * size, (page + 1) * size),
    getRowId: item => item.id,
    columns: [
      { accessorKey: 'title', header: '申请事项', cell: ({ row: { original: item } }) => <><ExpandableText text={item.title} expandLabel="展开" collapseLabel="收起" /><small className="preview-meta">{item.id}</small></> },
      { accessorKey: 'status', header: '状态', cell: ({ row: { original: item } }) => <Badge tone={tones[item.status]}>{item.status}</Badge> },
      { accessorKey: 'name', header: '申请人' },
      { accessorKey: 'team', header: '部门' },
      { accessorKey: 'date', header: '提交日期' },
      { accessorKey: 'amount', header: '金额（元）' },
    ],
  });
  const toolbar = <FilterBar label="筛选申请" className="preview-filters"
    advanced={{
      label: '筛选', expanded, onExpandedChange: setExpanded,
      appliedCount: status ? 1 : 0, appliedCountLabel: count => `已应用 ${count} 项筛选`,
      renderSheet: props => <Sheet {...props} closeLabel="关闭" />,
      content: <Select aria-label="审批状态" value={status} onChange={event => { setStatus(event.target.value); setPage(0); }}>
        <option value="">全部状态</option>{Object.keys(tones).map(value => <option key={value}>{value}</option>)}
      </Select>,
    }}
    actions={(query || status) ? <Button className="preview-reset" variant="ghost" aria-label="重置筛选" onClick={reset}><RotateCcw size={16} aria-hidden /></Button> : null}>
    <Input type="search" aria-label="搜索事项、单号或申请人" placeholder="搜索申请" value={query} onChange={event => { setQuery(event.target.value); setPage(0); }} />
  </FilterBar>;
  return <>
    <ListLayout toolbar={toolbar} pagination={
      <TablePagination label="申请分页" pageIndex={page} pageSize={size} pageSizeOptions={[5, 10, 20]} hideSinglePageNavigation
        total={filtered.length} hideWhenEmpty pageCount={Math.ceil(filtered.length / size)} summary={`共 ${filtered.length} 条`}
        onPageChange={setPage} onPageSizeChange={value => { setSize(value); setPage(0); }}
        labels={{ previous: '上一页', next: '下一页', pageSize: '每页', page: (n, total) => `${n} / ${total}`, goToPage: n => `第 ${n} 页` }} />
    }>
      <DataTableView table={table} label="费用申请" fill tableProps={{ style: { minWidth: 760 } }}
        emptyContent={<EmptyState action={<Button onClick={reset}>清空筛选</Button>}>没有匹配的申请</EmptyState>}
        headerProps={({ column }) => ({ 'data-numeric': column.id === 'amount', className: column.id === 'title' ? 'preview-request-title' : undefined })}
        cellProps={({ column }) => ({ 'data-numeric': column.id === 'amount', style: column.id === 'amount' || column.id === 'date' ? { whiteSpace: 'nowrap' } : undefined })}
        leadingColumn={{ header: null, headerProps: { style: { width: 52 } }, cell: ({ original }) => <Actions item={original} show={() => select(original)} /> }}
        wrapRow={({ original }, row) => <ContextMenu>
          <RowContextMenuTrigger>{row}</RowContextMenuTrigger>
          <ContextMenuPortal><ContextMenuContent><ContextMenuItem onSelect={() => select(original)}>查看详情</ContextMenuItem></ContextMenuContent></ContextMenuPortal>
        </ContextMenu>} />
    </ListLayout>
    {selected && <Dialog open title={selected.title} description={selected.id} closeLabel="关闭" onOpenChange={() => select(undefined)}
      onCloseAutoFocus={event => { event.preventDefault(); document.getElementById(selected.id)?.focus(); }}>
      {selected.team} · {selected.name} · ¥{selected.amount} · {selected.status}
    </Dialog>}
  </>;
}
