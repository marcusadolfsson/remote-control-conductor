import { PaneLayout } from '@/components/pane-layout'
import { Skeleton } from '@/design'

/**
 * Cold-load placeholder for the profile detail pane. It mirrors the pane's
 * real chrome rather than approximating it: the same `PaneLayout`, the same
 * header rule, and the surfaces panel drawn with its own borders and
 * paddings. Only the content inside it is a placeholder, so resolving the
 * profile swaps text in place instead of moving the panel.
 *
 * Only the very first app boot reaches this. Once a profile is selected the
 * header renders from sidebar-provided data immediately, and the surfaces
 * panel carries its own granular fallback.
 */
export function ProfileDetailSkeleton() {
  return (
    <PaneLayout
      header={
        <div className="flex items-center gap-3.5 border-b border-border-soft pb-5">
          <Skeleton className="h-11 w-11 rounded-xl" />
          <div className="min-w-0 flex-1">
            <Skeleton className="h-[27px] w-40 rounded-sm" />
            <Skeleton shape="text" className="mt-1 h-3.5 w-44" />
          </div>
          {/* Edit and the "…" trigger read as one 26px-tall control group. */}
          <Skeleton className="h-[26px] w-[72px] shrink-0 rounded-md" />
        </div>
      }
    >
      <div className="mb-3.5 overflow-hidden rounded-[10px] pane-wide:mb-6 border border-border bg-white/50 dark:bg-white/[0.035]">
        {[0, 1].map((surface) => (
          <div
            key={surface}
            className="flex min-h-[42px] items-center justify-between gap-3.5 border-t border-border-soft px-[13px] py-[9px] first:border-t-0"
          >
            <span className="flex min-w-0 items-center gap-[9px]">
              <Skeleton className="h-6 w-6 shrink-0 rounded-[7px]" />
              <span className="min-w-0">
                <Skeleton shape="text" className="h-3 w-24" />
                <Skeleton shape="text" className="mt-1.5 h-2.5 w-44" />
              </span>
            </span>
            <Skeleton className="h-7 w-28 shrink-0 rounded-[7px]" />
          </div>
        ))}
      </div>
    </PaneLayout>
  )
}
