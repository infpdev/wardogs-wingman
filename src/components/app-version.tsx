import { getVersion } from "@tauri-apps/api/app"
import { useEffect, useState } from "react"

export function AppVersion() {
  const [version, setVersion] = useState<string | null>(null)

  useEffect(() => {
    let active = true

    void getVersion()
      .then((currentVersion) => {
        if (active) {
          setVersion(currentVersion)
        }
      })
      .catch((reason: unknown) => {
        console.error("Failed to get Wingman version:", reason)
      })

    return () => {
      active = false
    }
  }, [])

  if (!version) {
    return null
  }

  return (
    <span className="rounded-md border border-border/60 px-2 py-1 text-[11px] font-medium text-muted-foreground tabular-nums">
      v{version}
    </span>
  )
}
