import { useEffect, useRef, useState } from "react"

import { cn } from "@/lib/utils"

type SplashProps = {
  active: boolean
  onComplete: () => void
}

const HOLD_MS = 2000
const FADE_MS = 450

export function Splash({ active, onComplete }: SplashProps) {
  const [fading, setFading] = useState(false)
  const onCompleteRef = useRef(onComplete)

  useEffect(() => {
    onCompleteRef.current = onComplete
  }, [onComplete])

  useEffect(() => {
    if (!active) {
      return
    }

    const fadeTimer = window.setTimeout(() => setFading(true), HOLD_MS)
    const completeTimer = window.setTimeout(
      () => onCompleteRef.current(),
      HOLD_MS + FADE_MS
    )

    return () => {
      window.clearTimeout(fadeTimer)
      window.clearTimeout(completeTimer)
    }
  }, [active])

  return (
    <div
      aria-hidden="true"
      className={cn(
        "fixed inset-0 z-50 flex items-center justify-center bg-background transition-opacity duration-450 ease-out",
        fading ? "pointer-events-none opacity-0" : "opacity-100"
      )}
    >
      <span className="bg-linear-to-b from-foreground via-foreground to-muted-foreground bg-clip-text pl-[0.42em] text-5xl font-semibold tracking-[0.42em] text-transparent select-none sm:text-6xl">
        WINGMAN
      </span>
    </div>
  )
}
