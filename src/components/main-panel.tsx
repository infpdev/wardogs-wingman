import { useCallback, useEffect, useMemo, useRef, useState } from "react"
import {
  Bug,
  CircleCheck,
  CircleX,
  Minus,
  Hammer,
  Package,
  ChevronsUp,
  Truck,
  X,
} from "lucide-react"
import { listen } from "@tauri-apps/api/event"
import { getCurrentWindow } from "@tauri-apps/api/window"

import {
  BindingGridCell,
  BindingRow,
  ResetBindingButton,
} from "@/components/main-panel/binding-controls"
import { AppVersion } from "@/components/app-version"
import {
  DEFAULT_BINDINGS,
  differsFromDefault,
  FKEY_OPTIONS,
  LOGISTICS_ROWS,
  MODIFIER_OPTIONS,
  MOUSE_OPTIONS,
  persistBinding,
  toBindingMap,
  type BindingMap,
} from "@/components/main-panel/binding-config"
import { FeatureCard } from "@/components/main-panel/feature-card"
import { KeyDropdown } from "@/components/key-dropdown"
import { KeyInput } from "@/components/key-input"
import { ResolutionWarning } from "@/components/resolution-warning"
import { UpdateCheck } from "@/components/update-check"
import {
  Tooltip,
  TooltipContent,
  TooltipProvider,
  TooltipTrigger,
} from "@/components/ui/tooltip"
import {
  getBuyTwice,
  getDefaultKeybinds,
  getKeybinds,
  type KeybindInfo,
  resetBinding as resetBindingCommand,
  setLogiBinding,
  showMainWindow,
  toggleBuyTwice,
} from "@/lib/commands"
import { formatKeyLabel, withCurrentOption } from "@/lib/keys"
import { isTauri } from "@/lib/tauri"
import { cn } from "@/lib/utils"

export function MainPanel({ onReady }: { onReady?: () => void }) {
  const preview = !isTauri()
  const [bindings, setBindings] = useState<BindingMap>(DEFAULT_BINDINGS)
  const [defaultBindings, setDefaultBindings] = useState<BindingMap | null>(
    preview ? DEFAULT_BINDINGS : null
  )
  const [error, setError] = useState<string | null>(null)
  const [settingsReady, setSettingsReady] = useState(preview)
  const [lastSaved, setLastSaved] = useState<string | null>(null)
  const [buyTwice, setBuyTwice] = useState(false)
  const [buyTwiceLoaded, setBuyTwiceLoaded] = useState(false)
  const bindingsRef = useRef<BindingMap>(DEFAULT_BINDINGS)
  const savedTimer = useRef<number | null>(null)
  const buyTwicePending = useRef(false)
  const logisticsBindingQueue = useRef<Promise<void>>(Promise.resolve())

  useEffect(() => {
    return () => {
      if (savedTimer.current !== null) {
        window.clearTimeout(savedTimer.current)
      }
    }
  }, [])

  useEffect(() => {
    if (preview) {
      return
    }

    let cancelled = false

    async function loadSettings() {
      const [keybindsResult, buyTwiceResult, defaultsResult] =
        await Promise.allSettled([
          getKeybinds(),
          getBuyTwice(),
          getDefaultKeybinds(),
        ])

      if (cancelled) {
        return
      }

      const errors: string[] = []

      if (keybindsResult.status === "fulfilled") {
        const next = { ...bindingsRef.current }

        for (const item of keybindsResult.value) {
          next[item.name] = item.key
        }

        bindingsRef.current = next
        setBindings(next)
      } else {
        errors.push(String(keybindsResult.reason))
      }

      if (buyTwiceResult.status === "fulfilled") {
        setBuyTwice(buyTwiceResult.value)
        setBuyTwiceLoaded(true)
      } else {
        errors.push(String(buyTwiceResult.reason))
      }

      if (
        keybindsResult.status === "fulfilled" &&
        defaultsResult.status === "fulfilled"
      ) {
        setDefaultBindings(toBindingMap(defaultsResult.value))
      } else if (defaultsResult.status === "rejected") {
        errors.push(String(defaultsResult.reason))
      }

      setError(errors.length ? errors.join("; ") : null)
      setSettingsReady(true)
      onReady?.()
    }

    void loadSettings()

    return () => {
      cancelled = true
    }
  }, [onReady, preview])

  useEffect(() => {
    if (preview) {
      return
    }

    let cancelled = false
    let unlisten: (() => void) | undefined

    void listen<{ keybinds: KeybindInfo[]; defaults: KeybindInfo[] }>(
      "keybinds-updated",
      ({ payload }) => {
        const next = { ...bindingsRef.current }
        for (const item of payload.keybinds) {
          next[item.name] = item.key
        }
        bindingsRef.current = next
        setBindings(next)
        setDefaultBindings(toBindingMap(payload.defaults))
      }
    )
      .then((stopListening) => {
        if (cancelled) {
          stopListening()
        } else {
          unlisten = stopListening
        }
      })
      .catch((reason: unknown) =>
        setError(`Failed to listen for keybind updates: ${String(reason)}`)
      )

    return () => {
      cancelled = true
      unlisten?.()
    }
  }, [preview])

  useEffect(() => {
    if (preview || !settingsReady) {
      return
    }

    void showMainWindow().catch((reason: unknown) =>
      setError(`Failed to show main window: ${String(reason)}`)
    )
  }, [preview, settingsReady])

  const updateBinding = useCallback(
    async (name: string, value: string) => {
      if (preview) {
        return
      }

      const previous = bindingsRef.current[name] ?? ""
      const optimistic = { ...bindingsRef.current, [name]: value }

      bindingsRef.current = optimistic
      setBindings(optimistic)
      setError(null)

      try {
        let updatedLogistics: KeybindInfo[] | null = null
        if (name.startsWith("logi_")) {
          const pendingUpdate = logisticsBindingQueue.current
            .catch(() => undefined)
            .then(() => setLogiBinding(name, value))
          logisticsBindingQueue.current = pendingUpdate.then(
            () => undefined,
            () => undefined
          )
          updatedLogistics = await pendingUpdate
        } else {
          await persistBinding(name, value)
        }

        if (updatedLogistics) {
          const updated = { ...bindingsRef.current }
          for (const binding of updatedLogistics) {
            if (LOGISTICS_ROWS.some((row) => row.name === binding.name)) {
              updated[binding.name] = binding.key
            }
          }
          bindingsRef.current = updated
          setBindings(updated)
        }

        setLastSaved(name)

        if (savedTimer.current !== null) {
          window.clearTimeout(savedTimer.current)
        }

        savedTimer.current = window.setTimeout(() => {
          setLastSaved((current) => (current === name ? null : current))
          savedTimer.current = null
        }, 1400)
      } catch (reason) {
        const reverted = { ...bindingsRef.current, [name]: previous }
        bindingsRef.current = reverted
        setBindings(reverted)
        setError(String(reason))
      }
    },
    [preview]
  )

  const handleResetBinding = useCallback(
    async (name: string) => {
      if (preview) {
        return
      }

      setError(null)

      try {
        const keybinds = await resetBindingCommand(name)
        const resetKey = keybinds.find((binding) => binding.name === name)
        if (!resetKey) {
          throw new Error(`Reset response did not include ${name}`)
        }

        const updated = { ...bindingsRef.current, [name]: resetKey.key }
        bindingsRef.current = updated
        setBindings(updated)
        setLastSaved(name)

        if (savedTimer.current !== null) {
          window.clearTimeout(savedTimer.current)
        }

        savedTimer.current = window.setTimeout(() => {
          setLastSaved((current) => (current === name ? null : current))
          savedTimer.current = null
        }, 1400)
      } catch (reason) {
        setError(String(reason))
      }
    },
    [preview]
  )

  const forwardModifierOptions = useMemo(
    () => withCurrentOption(MODIFIER_OPTIONS, bindings.forward_modifier),
    [bindings.forward_modifier]
  )

  const bobModifierOptions = useMemo(
    () => withCurrentOption(MODIFIER_OPTIONS, bindings.bob_modifier),
    [bindings.bob_modifier]
  )

  const controlsDisabled = preview
  const shouldShowReset = (name: string) =>
    differsFromDefault(bindings[name], defaultBindings?.[name])
  const handleBuyTwiceToggle = async () => {
    if (preview || !buyTwiceLoaded || buyTwicePending.current) {
      return
    }

    buyTwicePending.current = true
    setError(null)
    try {
      setBuyTwice(await toggleBuyTwice())
    } catch (reason) {
      setError(String(reason))
    } finally {
      buyTwicePending.current = false
    }
  }

  const handleTitlebarMouseDown = (event: React.MouseEvent<HTMLElement>) => {
    if (
      preview ||
      event.button !== 0 ||
      (event.target instanceof Element && event.target.closest("button, a"))
    ) {
      return
    }

    if (event.detail === 2) {
      void getCurrentWindow()
        .center()
        .catch((reason: unknown) => setError(String(reason)))
      return
    }

    void getCurrentWindow()
      .startDragging()
      .catch((reason: unknown) => setError(String(reason)))
  }

  const handleMinimize = () => {
    if (!preview) {
      void getCurrentWindow()
        .minimize()
        .catch((reason: unknown) => setError(String(reason)))
    }
  }

  const handleClose = () => {
    if (!preview) {
      void getCurrentWindow()
        .close()
        .catch((reason: unknown) => setError(String(reason)))
    }
  }

  return (
    <TooltipProvider delay={200}>
      <div className="wingman-shell flex h-full flex-col overflow-hidden">
        <header
          onMouseDown={handleTitlebarMouseDown}
          className="flex h-16 shrink-0 items-center justify-between border-b border-border/50 px-6"
        >
          <div className="flex items-center gap-2">
            <Tooltip>
              <TooltipTrigger
                render={
                  <a
                    href="https://github.com/infpdev/wardogs-wingman"
                    target="_blank"
                    rel="noreferrer"
                    aria-label="Wingman on GitHub"
                    className="flex cursor-pointer items-center gap-3 rounded-md opacity-75 transition-opacity hover:opacity-100 focus-visible:ring-2 focus-visible:ring-ring/50 focus-visible:outline-none"
                  />
                }
              >
                <img src="/icon.png" alt="" className="size-9 object-contain" />
                <div>
                  <p className="text-[14px] font-semibold tracking-[0.24em]">
                    WINGMAN
                  </p>
                  <p className="text-[12px] text-muted-foreground">
                    Wardogs Companion
                  </p>
                </div>
              </TooltipTrigger>
              <TooltipContent side="bottom">View on GitHub</TooltipContent>
            </Tooltip>
            <Tooltip>
              <TooltipTrigger
                render={
                  <a
                    href="https://infpdev.netlify.app/?wingman=1"
                    target="_blank"
                    rel="noreferrer"
                    aria-label="Request features / Report Bugs"
                    className="flex size-9 cursor-pointer items-center justify-center rounded-md text-muted-foreground transition-colors hover:bg-accent hover:text-foreground focus-visible:ring-2 focus-visible:ring-ring/50 focus-visible:outline-none"
                  />
                }
              >
                <Bug className="size-5" />
              </TooltipTrigger>
              <TooltipContent side="bottom">
                Request features / Report bugs
              </TooltipContent>
            </Tooltip>
            <AppVersion />
            <UpdateCheck />
          </div>
          <div className="flex items-center gap-1">
            <Tooltip>
              <TooltipTrigger
                render={
                  <button
                    type="button"
                    onClick={handleMinimize}
                    aria-label="Minimize window"
                    className="flex size-9 cursor-pointer items-center justify-center rounded-md text-muted-foreground transition-colors hover:bg-accent hover:text-foreground focus-visible:ring-2 focus-visible:ring-ring/50 focus-visible:outline-none"
                  />
                }
              >
                <Minus className="size-4" />
              </TooltipTrigger>
              <TooltipContent side="bottom">Minimize</TooltipContent>
            </Tooltip>
            <Tooltip>
              <TooltipTrigger
                render={
                  <button
                    type="button"
                    onClick={handleClose}
                    aria-label="Close window"
                    className="flex size-9 cursor-pointer items-center justify-center rounded-md text-muted-foreground transition-colors hover:bg-destructive/70 hover:text-foreground focus-visible:ring-2 focus-visible:ring-ring/50 focus-visible:outline-none"
                  />
                }
              >
                <X className="size-4" />
              </TooltipTrigger>
              <TooltipContent side="bottom">Close</TooltipContent>
            </Tooltip>
          </div>
        </header>

        <main className="flex min-h-0 flex-1 flex-col items-center justify-center overflow-y-auto px-8">
          <div className="mx-auto flex w-full max-w-6xl flex-col gap-3">
            {error ? (
              <div className="flex items-start gap-2 rounded-lg border border-destructive/30 bg-destructive/10 px-3 py-2 text-[14px] text-destructive">
                <CircleX className="mt-0.5 size-3.5 shrink-0" />
                <span className="min-w-0 flex-1">{error}</span>
                <button
                  type="button"
                  onClick={() => setError(null)}
                  className="shrink-0 text-[13px] font-medium underline-offset-2 hover:underline"
                >
                  Dismiss
                </button>
              </div>
            ) : null}

            <div className="grid grid-cols-[minmax(0,1.15fr)_minmax(0,0.85fr)] items-stretch gap-4">
              <div className="flex h-full min-h-0 flex-col gap-4">
                {/* Forward holder card */}
                <FeatureCard
                  icon={ChevronsUp}
                  title="Forward Holder"
                  description="Holds the forward key down."
                  className="min-h-0 flex-1"
                  childrenClassName="flex flex-1 flex-col justify-center"
                >
                  <BindingRow
                    label="Modifier"
                    saved={lastSaved === "forward_modifier"}
                  >
                    <KeyDropdown
                      value={formatKeyLabel(bindings.forward_modifier)}
                      options={forwardModifierOptions}
                      onChange={(value) =>
                        void updateBinding("forward_modifier", value)
                      }
                      disabled={controlsDisabled}
                      ariaLabel="Forward modifier"
                    />
                  </BindingRow>
                  <div className="grid grid-cols-[minmax(0,0.9fr)_minmax(0,1fr)_minmax(0,1fr)] items-center gap-x-3 gap-y-4 pt-3 pb-3">
                    <div className="flex items-center gap-1.5">
                      <p className="text-[13px] font-semibold">
                        Helicopter keys
                      </p>
                      {lastSaved === "collective_raise" ||
                      lastSaved === "forward_cancel_1" ? (
                        <span className="flex items-center gap-0.5 text-[11px] font-medium text-emerald-600 dark:text-emerald-400">
                          <CircleCheck className="size-3" />
                          Saved
                        </span>
                      ) : null}
                    </div>
                    <BindingGridCell
                      label="Raise"
                      name="collective_raise"
                      resetLabel="Helicopter raise"
                      showReset={shouldShowReset("collective_raise")}
                      value={bindings.collective_raise}
                      onReset={handleResetBinding}
                      onChange={(value) =>
                        void updateBinding("collective_raise", value)
                      }
                      disabled={controlsDisabled}
                      ariaLabel="Helicopter collective raise key"
                    />
                    <BindingGridCell
                      label="Lower"
                      name="forward_cancel_1"
                      resetLabel="Helicopter lower"
                      showReset={shouldShowReset("forward_cancel_1")}
                      value={bindings.forward_cancel_1}
                      onReset={handleResetBinding}
                      onChange={(value) =>
                        void updateBinding("forward_cancel_1", value)
                      }
                      disabled={controlsDisabled}
                      ariaLabel="Helicopter collective lower key"
                    />
                    <div className="col-span-3 border-t border-border/50" />
                    <div className="flex items-center gap-1.5">
                      <p className="text-[13px] font-semibold">Ground keys</p>
                      {lastSaved === "forward" ||
                      lastSaved === "forward_cancel_2" ? (
                        <span className="flex items-center gap-0.5 text-[11px] font-medium text-emerald-600 dark:text-emerald-400">
                          <CircleCheck className="size-3" />
                          Saved
                        </span>
                      ) : null}
                    </div>
                    <BindingGridCell
                      label="Forward"
                      name="forward"
                      resetLabel="Ground forward"
                      showReset={shouldShowReset("forward")}
                      value={bindings.forward}
                      onReset={handleResetBinding}
                      onChange={(value) => void updateBinding("forward", value)}
                      disabled={controlsDisabled}
                      ariaLabel="Ground vehicle forward key"
                    />
                    <BindingGridCell
                      label="Brake"
                      name="forward_cancel_2"
                      resetLabel="Ground brake"
                      showReset={shouldShowReset("forward_cancel_2")}
                      value={bindings.forward_cancel_2}
                      onReset={handleResetBinding}
                      onChange={(value) =>
                        void updateBinding("forward_cancel_2", value)
                      }
                      disabled={controlsDisabled}
                      ariaLabel="Ground vehicle brake key"
                    />
                  </div>
                </FeatureCard>

                {/* Bob the builder card */}
                <FeatureCard
                  icon={Hammer}
                  title="Bob the Builder"
                  description="Holds the build key down."
                  className="shrink-0"
                  childrenClassName="flex flex-1 flex-col justify-center"
                >
                  <BindingRow
                    label="Modifier"
                    saved={lastSaved === "bob_modifier"}
                  >
                    <KeyDropdown
                      value={formatKeyLabel(bindings.bob_modifier)}
                      options={bobModifierOptions}
                      onChange={(value) =>
                        void updateBinding("bob_modifier", value)
                      }
                      disabled={controlsDisabled}
                      ariaLabel="Bob modifier"
                    />
                  </BindingRow>
                  <BindingRow
                    label="Mouse button"
                    hint="Build button"
                    saved={lastSaved === "primary_use"}
                    leadingControl={
                      shouldShowReset("primary_use") ? (
                        <ResetBindingButton
                          name="primary_use"
                          label="Bob latch key"
                          onReset={handleResetBinding}
                          disabled={controlsDisabled}
                        />
                      ) : undefined
                    }
                  >
                    <KeyDropdown
                      value={formatKeyLabel(bindings.primary_use)}
                      options={MOUSE_OPTIONS}
                      onChange={(value) =>
                        void updateBinding("primary_use", value)
                      }
                      disabled={controlsDisabled}
                      ariaLabel="Bob mouse button"
                    />
                  </BindingRow>
                </FeatureCard>
              </div>

              <div className="flex h-full min-h-0 flex-col gap-4">
                {/* Deposit holder card */}
                <FeatureCard
                  icon={Package}
                  title="Deposit / Revive Holder"
                  description="Holds the interact key down."
                >
                  <BindingRow
                    label="Interact key"
                    hint="Hold for 1.5 s to latch"
                    saved={lastSaved === "deposit"}
                    leadingControl={
                      shouldShowReset("deposit") ? (
                        <ResetBindingButton
                          name="deposit"
                          label="Deposit interact"
                          onReset={handleResetBinding}
                          disabled={controlsDisabled}
                        />
                      ) : undefined
                    }
                  >
                    <KeyInput
                      value={bindings.deposit}
                      onChange={(value) => void updateBinding("deposit", value)}
                      disabled={controlsDisabled}
                      ariaLabel="Deposit interact key"
                    />
                  </BindingRow>
                </FeatureCard>

                {/* Logistics card */}
                <FeatureCard
                  icon={Truck}
                  title="Logistics"
                  titleAction={
                    <div className="flex shrink-0 items-center gap-2">
                      <span aria-hidden="true" className="h-4 w-px bg-border" />
                      <Tooltip>
                        <TooltipTrigger
                          render={
                            <button
                              type="button"
                              role="switch"
                              aria-label="Buy two pallets for Urals"
                              aria-checked={buyTwice}
                              disabled={preview || !buyTwiceLoaded}
                              onClick={() => void handleBuyTwiceToggle()}
                              className="flex cursor-pointer items-center gap-1.5 rounded-md py-1 text-[12px] font-medium text-muted-foreground transition-colors hover:text-foreground focus-visible:ring-2 focus-visible:ring-ring/50 focus-visible:outline-none disabled:cursor-not-allowed disabled:opacity-50"
                            />
                          }
                        >
                          <span>Buy twice</span>
                          <span
                            aria-hidden="true"
                            className={cn(
                              "relative inline-flex h-4 w-7 items-center rounded-full p-0.5 transition-colors",
                              buyTwice ? "bg-primary" : "bg-muted"
                            )}
                          >
                            <span
                              className={cn(
                                "size-3 rounded-full shadow-sm transition-all",
                                buyTwice
                                  ? "translate-x-3 bg-background"
                                  : "translate-x-px bg-primary/70"
                              )}
                            />
                          </span>
                        </TooltipTrigger>
                        <TooltipContent>
                          Buy two pallets for Urals
                        </TooltipContent>
                      </Tooltip>
                    </div>
                  }
                  description="One-tap purchase macros for the logistics menu."
                  className="min-h-0 flex-1"
                  footer={
                    <p className="rounded-lg border border-dashed border-border/60 bg-background/40 p-3 text-[12px] leading-4 text-muted-foreground">
                      Each shortcut opens the garage, buys the pallet, and
                      closes the menu. Pick keys the game does not already use.
                    </p>
                  }
                >
                  {LOGISTICS_ROWS.map((row) => (
                    <BindingRow
                      key={row.name}
                      label={row.label}
                      hint={row.hint}
                      saved={lastSaved === row.name}
                      controlClassName="w-32"
                    >
                      <KeyDropdown
                        value={formatKeyLabel(bindings[row.name] ?? "F9")}
                        options={FKEY_OPTIONS}
                        onChange={(value) =>
                          void updateBinding(row.name, value)
                        }
                        disabled={controlsDisabled}
                        ariaLabel={`${row.label} logistics key`}
                      />
                    </BindingRow>
                  ))}
                </FeatureCard>
              </div>
            </div>
          </div>
        </main>
      </div>
      <ResolutionWarning />
    </TooltipProvider>
  )
}
