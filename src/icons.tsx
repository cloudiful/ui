import {
  Star,
  ChartNoAxesCombined,
  FileText,
  Wallet,
  Newspaper,
  Bot,
  Sparkles,
  Download,
  Shield,
  Database,
  Users,
  Settings,
  ListChecks,
  House,
  CircleHelp,
} from 'lucide-react';

const icons = {
  star: Star,
  chart: ChartNoAxesCombined,
  file: FileText,
  wallet: Wallet,
  news: Newspaper,
  bot: Bot,
  sparkles: Sparkles,
  download: Download,
  shield: Shield,
  database: Database,
  users: Users,
  settings: Settings,
  tasks: ListChecks,
  home: House,
};

export function NavigationIcon({ name }: { name: string }) {
  const Icon = Object.hasOwn(icons, name)
    ? icons[name as keyof typeof icons]
    : CircleHelp;
  return <Icon size={16} aria-hidden="true" focusable="false" />;
}
