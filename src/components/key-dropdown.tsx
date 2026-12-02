import { useState } from "react"
import { ChevronDown } from "lucide-react"

import {
  DropdownMenu,
  DropdownMenuContent,
  DropdownMenuRadioGroup,
  DropdownMenuRadioItem,
  DropdownMenuTrigger,
} from "@/components/ui/dropdown-menu"
import { cn } from "@/lib/utils"

export type KeyOption = {
  value: string
  label: string
}

type KeyDropdownProps = {
  value: string
  options: KeyOption[]
  onChange: (value: string) => void
  disabled?: boolean
  ariaLabel: string
  className?: string
}

export function KeyDropdown({
  value,
  options,
  onChange,
  disabled = false,
  ariaLabel,
  className,
}: KeyDropdownProps) {
  const [open, setOpen] = useState(false)
  const current = options.find((option) => option.value === value) ?? {
    value,
    label: value,
  }

  return (
    <DropdownMenu open={open} onOpenChange={setOpen}>
      <DropdownMenuTrigger
        disabled={disabled}
        render={
          <button
            type="button"
            aria-label={ariaLabel}
            className={cn(
              "group flex h-10 w-full items-center justify-between gap-2 rounded-lg border border-border/70 bg-background/60 px-3 text-left text-[15px] font-medium shadow-sm transition-colors outline-none hover:border-border hover:bg-accent/40 focus-visible:border-ring focus-visible:ring-2 focus-visible:ring-ring/40 disabled:pointer-events-none disabled:opacity-50",
              className
            )}
          />
        }
      >
        <span className="truncate">{current.label}</span>
        <ChevronDown className="size-3.5 shrink-0 text-muted-foreground transition-transform duration-150 group-aria-expanded:rotate-180" />
      </DropdownMenuTrigger>
      <DropdownMenuContent className="min-w-(--anchor-width)">
        <DropdownMenuRadioGroup
          value={value}
          onValueChange={(nextValue) => {
            onChange(nextValue)
            setOpen(false)
          }}
        >
          {options.map((option) => (
            <DropdownMenuRadioItem key={option.value} value={option.value}>
              {option.label}
            </DropdownMenuRadioItem>
          ))}
        </DropdownMenuRadioGroup>
      </DropdownMenuContent>
    </DropdownMenu>
  )
}
