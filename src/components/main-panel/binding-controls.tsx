import type { ReactNode } from "react"
import { CircleCheck, RotateCcw } from "lucide-react"

import { KeyInput } from "@/components/key-input"
import {
  Tooltip,
  TooltipContent,
  TooltipTrigger,
} from "@/components/ui/tooltip"
import { cn } from "@/lib/utils"

export function BindingRow({
  label,
  hint,
  saved,
  controlClassName,
  leadingControl,
  children,
}: {
  label: string
  hint?: string
  saved?: boolean
  controlClassName?: string
  leadingControl?: ReactNode
  children: ReactNode
}) {
  return (
    <div className="flex items-center justify-between gap-4">
      <div className="min-w-0">
        <div className="flex items-center gap-1.5">
          <p className="text-[14px] font-medium">{label}</p>
          {saved ? (
            <span className="flex items-center gap-0.5 text-[12px] font-medium text-emerald-600 dark:text-emerald-400">
              <CircleCheck className="size-3" />
              Saved
            </span>
          ) : null}
        </div>
        {hint ? (
          <p className="mt-0.5 text-[12px] leading-4 text-muted-foreground">
            {hint}
          </p>
        ) : null}
      </div>
      <div className="flex shrink-0 items-center gap-1.5">
        {leadingControl}
        <div className={cn("w-36 shrink-0", controlClassName)}>{children}</div>
      </div>
    </div>
  )
}

export function BindingGridCell({
  label,
  name,
  resetLabel,
  showReset,
  ariaLabel,
  value,
  onChange,
  onReset,
  disabled,
}: {
  label: string
  name: string
  resetLabel: string
  showReset: boolean
  ariaLabel: string
  value: string
  onChange: (value: string) => void
  onReset: (name: string) => void
  disabled: boolean
}) {
  return (
    <div className="ml-auto w-full space-y-1">
      <div className="relative ml-auto flex h-4 w-36 items-center justify-center">
        <p className="text-center text-[12px] leading-4 font-medium">{label}</p>
      </div>
      <div className="flex items-center justify-end gap-1.5">
        {showReset ? (
          <ResetBindingButton
            name={name}
            label={resetLabel}
            onReset={onReset}
            disabled={disabled}
          />
        ) : null}
        <div className="w-36 shrink-0">
          <KeyInput
            value={value}
            onChange={onChange}
            disabled={disabled}
            ariaLabel={ariaLabel}
          />
        </div>
      </div>
    </div>
  )
}

export function ResetBindingButton({
  name,
  label,
  onReset,
  disabled,
}: {
  name: string
  label: string
  onReset: (name: string) => void
  disabled: boolean
}) {
  return (
    <Tooltip>
      <TooltipTrigger
        render={
          <button
            type="button"
            aria-label={`Reset ${label} binding`}
            disabled={disabled}
            onClick={() => onReset(name)}
            className="flex size-5 shrink-0 cursor-pointer items-center justify-center rounded text-muted-foreground transition-colors hover:text-foreground focus-visible:ring-2 focus-visible:ring-ring/50 focus-visible:outline-none disabled:cursor-not-allowed disabled:opacity-50"
          />
        }
      >
        <RotateCcw className="size-3.5" />
      </TooltipTrigger>
      <TooltipContent side="top">Reset {label} to default</TooltipContent>
    </Tooltip>
  )
}
