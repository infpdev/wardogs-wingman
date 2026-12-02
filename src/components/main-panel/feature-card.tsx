import type { ComponentType, ReactNode } from "react"

import { cn } from "@/lib/utils"

type FeatureCardProps = {
  icon: ComponentType<{ className?: string }>
  title: string
  titleAction?: ReactNode
  description: string
  children: ReactNode
  footer?: ReactNode
  className?: string
  childrenClassName?: string
}

export function FeatureCard({
  icon: Icon,
  title,
  titleAction,
  description,
  children,
  footer,
  className,
  childrenClassName,
}: FeatureCardProps) {
  return (
    <section
      className={cn(
        "flex flex-col rounded-xl border border-border/60 bg-card/70 p-5 shadow-sm",
        className
      )}
    >
      <div className="flex items-center gap-3">
        <div className="flex size-10 shrink-0 items-center justify-center rounded-lg border border-border/60 bg-background/70 text-primary">
          <Icon className="size-5" />
        </div>
        <div className="min-w-0 flex-1">
          <div className="flex items-center gap-2">
            <h2 className="text-[15px] font-semibold tracking-tight">
              {title}
            </h2>
            {titleAction}
          </div>
          <p className="text-[13px] leading-4 text-muted-foreground">
            {description}
          </p>
        </div>
      </div>
      <div className={cn("mt-4 space-y-2.5", childrenClassName)}>
        {children}
      </div>
      {footer ? <div className="mt-auto pt-4">{footer}</div> : null}
    </section>
  )
}
