import type { ReactNode } from 'react';
import { cn } from '../cn';

import { objectCardClass, type ObjectCardKind } from './objectCardClass';

export function ObjectCard({
  kind = 'default',
  as: Comp = 'div',
  className,
  children,
}: {
  kind?: ObjectCardKind;
  as?: 'div' | 'article' | 'section';
  className?: string;
  children: ReactNode;
}) {
  return <Comp className={cn(objectCardClass(kind), className)}>{children}</Comp>;
}
