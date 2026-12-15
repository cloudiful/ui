import { Skeleton } from '../controls';
import { Alert, type FeedbackProps } from './index';

export type StateProps = Pick<FeedbackProps, 'role' | 'density' | 'title' | 'children' | 'action'>;

export function EmptyState(props: StateProps) {
  return <Alert className="cfui-state" {...props} />;
}

export function LoadingState({ children, ...props }: StateProps) {
  return <Alert className="cfui-state" tone="info" {...props}><Skeleton aria-hidden />{children}</Alert>;
}

export function ErrorState(props: StateProps) {
  return <Alert className="cfui-state" tone="danger" {...props} />;
}
