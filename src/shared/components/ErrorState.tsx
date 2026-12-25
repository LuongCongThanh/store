import type { LucideIcon } from 'lucide-react';
import { AlertCircle } from 'lucide-react';
import type { ReactNode } from 'react';

import { Button } from '@/shared/components/Button';
import { cn } from '@/shared/styles/cn';

interface ErrorStateProps {
  readonly title?: string;
  readonly description?: string;
  readonly retryLabel?: string;
  readonly icon?: LucideIcon;
  readonly onRetry?: () => void;
  /** A way out beside the retry, such as a link back to a listing. */
  readonly action?: ReactNode;
  readonly className?: string;
}

export function ErrorState({
  title = 'Something went wrong',
  description = 'Please try again in a moment.',
  retryLabel = 'Retry',
  icon: Icon = AlertCircle,
  onRetry,
  action,
  className,
}: ErrorStateProps): React.JSX.Element {
  return (
    <div
      role="alert"
      aria-live="assertive"
      className={cn('flex flex-col items-center justify-center rounded-xl border border-dashed px-6 py-12 text-center', className)}
    >
      <div className="bg-error-50 dark:bg-error-700/20 mb-4 rounded-full p-4">
        <Icon className="text-error-500 size-8" />
      </div>
      <h3 className="text-foreground text-lg font-semibold">{title}</h3>
      <p className="text-muted-foreground mt-2 max-w-md text-sm">{description}</p>
      {onRetry != null || action != null ? (
        <div className="mt-6 flex flex-wrap items-center justify-center gap-3">
          {onRetry != null ? (
            <Button className="min-w-30" onClick={onRetry}>
              {retryLabel}
            </Button>
          ) : null}
          {action}
        </div>
      ) : null}
    </div>
  );
}
