import type { ComponentProps } from 'react';
import { Tabs as Primitive } from 'radix-ui';

export const Tabs = Primitive.Root;
export const TabsContent = Primitive.Content;

export function TabsList({ className = '', ...props }: ComponentProps<typeof Primitive.List>) {
  return <Primitive.List {...props} className={`cfui-tabs ${className}`} />;
}

export function TabsTrigger({ className = '', ...props }: ComponentProps<typeof Primitive.Trigger>) {
  return <Primitive.Trigger {...props} className={`cfui-tab ${className}`} />;
}
