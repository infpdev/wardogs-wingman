import { getVersion } from "@tauri-apps/api/app"
import { Download, RefreshCw } from "lucide-react"
import { useCallback, useEffect, useRef, useState } from "react"

import {
  Tooltip,
  TooltipContent,
  TooltipTrigger,
} from "@/components/ui/tooltip"

const VERSION_HISTORY_URL =
  "https://raw.githubusercontent.com/infpdev/wardogs-wingman/refs/heads/main/version.json"
const RELEASES_URL =
  "https://github.com/infpdev/wardogs-wingman/releases/latest/"

type VersionNews = {
  whatsNew: string[]
}

type UpdateState =
  | { kind: "checking" }
  | { kind: "current" }
  | { kind: "available"; current: string; versions: [string, VersionNews][] }
  | { kind: "error"; message: string }

function compareVersions(left: string, right: string) {
  const leftParts = left.split(".").map(Number)
  const rightParts = right.split(".").map(Number)

  for (let index = 0; index < 3; index += 1) {
    const difference = (leftParts[index] ?? 0) - (rightParts[index] ?? 0)
    if (difference !== 0) {
      return difference
    }
  }

  return 0
}

function parseVersionHistory(value: unknown): [string, VersionNews][] {
  if (!value || typeof value !== "object" || Array.isArray(value)) {
    throw new Error("Version history must be a JSON object.")
  }

  return Object.entries(value).map(([version, entry]) => {
    if (!/^\d+\.\d+\.\d+$/.test(version)) {
      throw new Error(`Invalid version in version history: ${version}`)
    }
    const whatsNew =
      entry && typeof entry === "object"
        ? (entry as Record<string, unknown>).whatsNew
        : undefined
    if (
      !Array.isArray(whatsNew) ||
      !whatsNew.every((item: unknown) => typeof item === "string")
    ) {
      throw new Error(`Invalid what's-new entry for version ${version}.`)
    }
    return [version, { whatsNew: whatsNew as string[] }]
  })
}

export function UpdateCheck() {
  const [updateState, setUpdateState] = useState<UpdateState>({
    kind: "checking",
  })
  const [open, setOpen] = useState(false)
  const popupRef = useRef<HTMLDivElement>(null)

  const fetchUpdateState = useCallback(async (signal?: AbortSignal) => {
    try {
      const current = await getVersion()
      const response = await fetch(`${VERSION_HISTORY_URL}?t=${Date.now()}`, {
        cache: "no-store",
        signal,
      })
      if (!response.ok) {
        throw new Error(`Version check returned HTTP ${response.status}.`)
      }

      const history = parseVersionHistory(await response.json())
      const newerVersions = history
        .filter(([version]) => compareVersions(version, current) > 0)
        .sort(([left], [right]) => compareVersions(right, left))

      return newerVersions.length
        ? ({ kind: "available", current, versions: newerVersions } as const)
        : ({ kind: "current" } as const)
    } catch (reason) {
      if (signal?.aborted) {
        return null
      }
      const message = reason instanceof Error ? reason.message : String(reason)
      console.error("Wingman update check failed:", reason)
      return { kind: "error", message } as const
    }
  }, [])

  useEffect(() => {
    const controller = new AbortController()
    void fetchUpdateState(controller.signal).then((result) => {
      if (result) {
        setUpdateState(result)
      }
    })
    return () => controller.abort()
  }, [fetchUpdateState])

  useEffect(() => {
    if (!open) {
      return
    }

    const handlePointerDown = (event: PointerEvent) => {
      if (
        event.target instanceof Node &&
        !popupRef.current?.contains(event.target)
      ) {
        setOpen(false)
      }
    }

    document.addEventListener("pointerdown", handlePointerDown)
    return () => document.removeEventListener("pointerdown", handlePointerDown)
  }, [open])

  const isAvailable = updateState.kind === "available"
  const hasError = updateState.kind === "error"
  if (!isAvailable && !hasError) {
    return null
  }

  return (
    <div
      ref={popupRef}
      className="relative"
      onMouseDown={(event) => event.stopPropagation()}
    >
      <Tooltip>
        <TooltipTrigger
          render={
            <button
              type="button"
              onClick={() => setOpen((previous) => !previous)}
              aria-expanded={open}
              aria-label={
                isAvailable ? "Update available" : "Update check failed"
              }
              className="flex h-9 cursor-pointer items-center gap-1.5 rounded-md px-2 text-[12px] font-medium text-primary transition-colors hover:bg-primary/10 focus-visible:ring-2 focus-visible:ring-ring/50 focus-visible:outline-none"
            />
          }
        >
          {isAvailable ? (
            <>
              <Download className="size-3.5" />
              Update available
            </>
          ) : (
            <>
              <RefreshCw className="size-3.5" />
              Update check failed
            </>
          )}
        </TooltipTrigger>
        <TooltipContent side="bottom">
          {isAvailable ? "View what's new" : "Click to retry the update check"}
        </TooltipContent>
      </Tooltip>

      {open && (
        <section
          role="dialog"
          aria-label={isAvailable ? "Wingman updates" : "Update check error"}
          className="absolute top-11 left-0 z-50 w-80 rounded-xl border border-border/70 bg-popover p-4 text-popover-foreground shadow-xl"
        >
          {isAvailable ? (
            <>
              <h2 className="text-sm font-semibold">Update available</h2>
              <p className="mt-1 text-xs text-muted-foreground">
                Current version: v{updateState.current}
              </p>
              <div className="mt-3 max-h-56 space-y-3 overflow-y-auto pr-1">
                {updateState.versions.map(([version, news]) => (
                  <article
                    key={version}
                    className="rounded-lg border border-border/60 bg-background/60 p-3"
                  >
                    <h3 className="text-[13px] font-semibold">v{version}</h3>
                    <ul className="mt-1 list-disc space-y-1 pl-4 text-xs leading-relaxed text-muted-foreground">
                      {news.whatsNew.map((item, index) => (
                        <li key={`${version}-${index}`}>{item}</li>
                      ))}
                    </ul>
                  </article>
                ))}
              </div>
              <div className="mt-4 flex justify-end gap-2">
                <button
                  type="button"
                  onClick={() => setOpen(false)}
                  className="h-8 cursor-pointer rounded-md px-3 text-xs text-muted-foreground transition-colors hover:bg-accent hover:text-foreground"
                >
                  Cancel
                </button>
                <a
                  href={RELEASES_URL}
                  target="_blank"
                  rel="noreferrer"
                  className="inline-flex h-8 cursor-pointer items-center gap-1.5 rounded-md bg-primary px-3 text-xs font-medium text-primary-foreground transition-colors hover:bg-primary/80"
                >
                  <Download className="size-3.5" />
                  Download
                </a>
              </div>
            </>
          ) : (
            <>
              <h2 className="text-sm font-semibold">
                Couldn’t check for updates
              </h2>
              <p className="mt-2 text-xs leading-relaxed text-muted-foreground">
                {updateState.message}
              </p>
              <div className="mt-4 flex justify-end gap-2">
                <button
                  type="button"
                  onClick={() => setOpen(false)}
                  className="h-8 cursor-pointer rounded-md px-3 text-xs text-muted-foreground transition-colors hover:bg-accent hover:text-foreground"
                >
                  Cancel
                </button>
                <button
                  type="button"
                  onClick={() => {
                    setUpdateState({ kind: "checking" })
                    void fetchUpdateState().then((result) => {
                      if (result) {
                        setUpdateState(result)
                      }
                    })
                  }}
                  className="inline-flex h-8 cursor-pointer items-center gap-1.5 rounded-md bg-primary px-3 text-xs font-medium text-primary-foreground transition-colors hover:bg-primary/80"
                >
                  <RefreshCw className="size-3.5" />
                  Retry
                </button>
              </div>
            </>
          )}
        </section>
      )}
    </div>
  )
}
