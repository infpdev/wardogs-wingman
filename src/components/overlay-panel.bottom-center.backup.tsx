import type { ReactNode } from "react"

import { cn } from "@/lib/utils"
import { formatKeyLabel } from "@/lib/keys"
import { useOverlay } from "@/hooks/useOverlay"
import type { KeybindInfo } from "@/lib/commands"

function getKey(keybinds: KeybindInfo[], name: string) {
  const key = keybinds.find((binding) => binding.name === name)?.key
  return key ? formatKeyLabel(key) : "—"
}

function getRawKey(keybinds: KeybindInfo[], name: string) {
  return keybinds.find((binding) => binding.name === name)?.key
}

function OverlayRow({
  label,
  active,
  children,
}: {
  label: string
  active: boolean
  children: ReactNode
}) {
  return (
    <div className="flex min-w-0 flex-col items-center justify-center gap-0.5 px-3 py-0 text-center">
      <span className="truncate text-[12px] font-semibold tracking-wide text-foreground">
        {label}
      </span>
      <span
        className={cn(
          "min-w-0 text-[12px] leading-4",
          active ? "font-medium text-primary" : "text-muted-foreground"
        )}
      >
        {children}
      </span>
    </div>
  )
}

export function OverlayPanel() {
  const { status, keybinds, focused, ready, error } = useOverlay()
  const opacity = focused
    ? "opacity-100 transition-opacity duration-200"
    : "opacity-10 transition-opacity duration-200"

  if (error) {
    return (
      <div
        className={cn("flex h-full items-center justify-center p-2", opacity)}
      >
        <div className="rounded-lg border border-border/60 bg-background/85 px-3 py-2 text-[12px] text-destructive shadow-md backdrop-blur">
          Overlay unavailable: {error}
        </div>
      </div>
    )
  }

  if (!ready) {
    return <div aria-busy="true" className={cn("h-full", opacity)} />
  }

  const modifier = getKey(keybinds, "forward_modifier")
  const helicopterKeyValue = getRawKey(keybinds, "collective_raise")
  const groundKeyValue = getRawKey(keybinds, "forward")
  const helicopterKey = getKey(keybinds, "collective_raise")
  const groundKey = getKey(keybinds, "forward")
  const forwardKeysMatch =
    helicopterKeyValue !== undefined &&
    groundKeyValue !== undefined &&
    helicopterKeyValue.toUpperCase() === groundKeyValue.toUpperCase()
  const depositKey = getKey(keybinds, "deposit")
  const bobModifier = getKey(keybinds, "bob_modifier")
  const bobKey = getKey(keybinds, "primary_use")

  return (
    <main
      className={cn(
        "flex h-full w-full items-center justify-center px-1 pt-0.5 pb-0",
        opacity
      )}
    >
      <div className="grid h-full w-full grid-cols-3 divide-x-2 divide-border rounded-t-lg rounded-b-none border border-border/70 bg-background/80 shadow-lg backdrop-blur-md">
        <OverlayRow label="Forward Holder" active={status.forward}>
          {status.forward ? (
            `Holding ${formatKeyLabel(status.forwardKey ?? helicopterKey)}`
          ) : (
            <span className="block">
              {forwardKeysMatch
                ? `Press ${modifier} + ${helicopterKey} to hold ${helicopterKey}`
                : `Press ${modifier} + ${helicopterKey} / ${groundKey} to hold ${helicopterKey} / ${groundKey}`}
            </span>
          )}
        </OverlayRow>
        <OverlayRow label="Deposit Holder" active={status.deposit}>
          {status.deposit
            ? `Holding ${depositKey}`
            : `Hold ${depositKey} to hold ${depositKey}`}
        </OverlayRow>
        <OverlayRow label="Bob Holder" active={status.bob}>
          {status.bob
            ? `Holding ${bobKey}`
            : `Press ${bobModifier} + ${bobKey} for bob`}
        </OverlayRow>
      </div>
    </main>
  )
}
