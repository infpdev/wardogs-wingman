import { useCallback, useState } from "react"

import { MainPanel } from "@/components/main-panel"
import { OverlayPanel } from "@/components/overlay-panel"
import { Splash } from "@/components/splash"
import { getCurrentWindow } from "@tauri-apps/api/window"
import { isTauri } from "@/lib/tauri"

export default function App() {
  const isOverlay = isTauri() && getCurrentWindow().label === "overlay"
  const [mainReady, setMainReady] = useState(() => !isTauri())
  const [splashDone, setSplashDone] = useState(false)
  const handleMainReady = useCallback(() => setMainReady(true), [])

  if (isOverlay) {
    return <OverlayPanel />
  }

  return (
    <>
      <MainPanel onReady={handleMainReady} />
      {!splashDone ? (
        <Splash active={mainReady} onComplete={() => setSplashDone(true)} />
      ) : null}
    </>
  )
}
