import { useEffect, useRef, useState } from "react"
import { listen } from "@tauri-apps/api/event"
import { getCurrentWindow } from "@tauri-apps/api/window"

import { setOverlayExpanded, type KeybindInfo } from "@/lib/commands"
import { trackedInvoke } from "@/lib/tauri"

export interface OverlayStatus {
  forward: boolean
  forwardKey: string | null
  deposit: boolean
  bob: boolean
}

interface OverlaySnapshot {
  status: OverlayStatus
  keybinds: KeybindInfo[]
  focused: boolean
}

interface StatusUpdate {
  feature: "forward" | "deposit" | "bob"
  active: boolean
  key?: string | null
}

function getStatusPatch(update: StatusUpdate): Partial<OverlayStatus> {
  if (update.feature === "forward") {
    return {
      forward: update.active,
      forwardKey: update.active ? (update.key ?? null) : null,
    }
  }

  return { [update.feature]: update.active }
}

export function useOverlay() {
  const [status, setStatus] = useState<OverlayStatus>({
    forward: false,
    forwardKey: null,
    deposit: false,
    bob: false,
  })
  const [keybinds, setKeybinds] = useState<KeybindInfo[]>([])
  const [focused, setFocused] = useState(false)
  const [ready, setReady] = useState(false)
  const [layoutReady, setLayoutReady] = useState(false)
  const [error, setError] = useState<string | null>(null)

  const statusOverrides = useRef<Partial<OverlayStatus>>({})
  const latestKeybinds = useRef<KeybindInfo[] | null>(null)
  const latestFocus = useRef<boolean | null>(null)
  const showRequested = useRef(false)
  const layoutQueue = useRef<Promise<void>>(Promise.resolve())
  const layoutRequestId = useRef(0)

  useEffect(() => {
    let mounted = true
    const unlisteners: Array<() => void> = []

    async function setup() {
      const unlistenStatus = await listen<StatusUpdate>(
        "overlay-status",
        ({ payload }) => {
          const patch = getStatusPatch(payload)
          statusOverrides.current = { ...statusOverrides.current, ...patch }
          setStatus((previous) => ({ ...previous, ...patch }))
        }
      )

      if (!mounted) {
        unlistenStatus()
        return
      }

      unlisteners.push(unlistenStatus)

      const unlistenHotkeys = await listen<KeybindInfo[]>(
        "overlay-hotkeys",
        ({ payload }) => {
          latestKeybinds.current = payload
          setKeybinds(payload)
        }
      )

      if (!mounted) {
        unlistenHotkeys()
        return
      }

      unlisteners.push(unlistenHotkeys)

      const unlistenFocus = await listen<boolean>(
        "game-focus-changed",
        ({ payload }) => {
          latestFocus.current = payload
          setFocused(payload)
        }
      )

      if (!mounted) {
        unlistenFocus()
        return
      }

      unlisteners.push(unlistenFocus)

      const snapshot = await trackedInvoke<OverlaySnapshot>(
        "get_overlay_snapshot"
      )

      if (!mounted) {
        return
      }

      setStatus({ ...snapshot.status, ...statusOverrides.current })
      setKeybinds(latestKeybinds.current ?? snapshot.keybinds)
      setFocused(latestFocus.current ?? snapshot.focused)
      setReady(true)
    }

    void setup().catch((reason: unknown) => {
      if (mounted) {
        setError(String(reason))
      }
    })

    return () => {
      mounted = false
      unlisteners.forEach((unlisten) => unlisten())
    }
  }, [])

  const helicopterKey = keybinds.find(
    (binding) => binding.name === "collective_raise"
  )?.key
  const groundKey = keybinds.find((binding) => binding.name === "forward")?.key
  const needsExpandedHeight =
    ready &&
    !status.forward &&
    helicopterKey !== undefined &&
    groundKey !== undefined &&
    helicopterKey.toUpperCase() !== groundKey.toUpperCase()

  useEffect(() => {
    if (!ready) {
      return
    }

    const requestId = ++layoutRequestId.current
    layoutQueue.current = layoutQueue.current
      .catch(() => undefined)
      .then(() => setOverlayExpanded(needsExpandedHeight))
      .then(() => {
        if (requestId === layoutRequestId.current) {
          setLayoutReady(true)
        }
      })
      .catch((reason: unknown) => {
        if (requestId === layoutRequestId.current) {
          setError(`Failed to resize overlay: ${String(reason)}`)
          setLayoutReady(true)
        }
      })
  }, [ready, needsExpandedHeight])

  useEffect(() => {
    if ((!layoutReady && !error) || showRequested.current) {
      return
    }

    showRequested.current = true
    void getCurrentWindow()
      .show()
      .catch((reason: unknown) =>
        setError(`Failed to show overlay: ${String(reason)}`)
      )
  }, [layoutReady, error])

  return { status, keybinds, focused, ready, error }
}
