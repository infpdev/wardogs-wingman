import { useEffect, useRef, useState } from "react"

import { setInputCapture } from "@/lib/commands"
import { formatKeyLabel, keyboardEventToBinding } from "@/lib/keys"
import { cn } from "@/lib/utils"

type KeyInputProps = {
  value: string
  onChange: (value: string) => void
  disabled?: boolean
  ariaLabel: string
  className?: string
}

export function KeyInput({
  value,
  onChange,
  disabled = false,
  ariaLabel,
  className,
}: KeyInputProps) {
  const inputRef = useRef<HTMLInputElement>(null)
  const capturingRef = useRef(false)
  const invalidTimer = useRef<number | null>(null)
  const [capturing, setCapturing] = useState(false)
  const [invalid, setInvalid] = useState(false)

  useEffect(() => {
    return () => {
      if (capturingRef.current) {
        void setInputCapture(false).catch(() => undefined)
      }

      if (invalidTimer.current !== null) {
        window.clearTimeout(invalidTimer.current)
      }
    }
  }, [])

  function startCapture() {
    if (disabled || capturingRef.current) {
      return
    }

    capturingRef.current = true
    setCapturing(true)
    void setInputCapture(true).catch(() => undefined)
  }

  function stopCapture() {
    if (!capturingRef.current) {
      return
    }

    capturingRef.current = false
    setCapturing(false)
    void setInputCapture(false).catch(() => undefined)
  }

  function flashInvalid() {
    setInvalid(true)

    if (invalidTimer.current !== null) {
      window.clearTimeout(invalidTimer.current)
    }

    invalidTimer.current = window.setTimeout(() => {
      setInvalid(false)
      invalidTimer.current = null
    }, 700)
  }

  function handleKeyDown(event: React.KeyboardEvent<HTMLInputElement>) {
    // Let Tab keep its normal focus-navigation behavior.
    if (event.key === "Tab") {
      return
    }

    event.preventDefault()
    event.stopPropagation()

    if (event.key === "Escape") {
      stopCapture()
      inputRef.current?.blur()
      return
    }

    const binding = keyboardEventToBinding(event.nativeEvent)

    if (!binding) {
      flashInvalid()
      return
    }

    onChange(binding)
    stopCapture()
    inputRef.current?.blur()
  }

  return (
    <input
      ref={inputRef}
      readOnly
      value={capturing ? "Press a key…" : formatKeyLabel(value)}
      onFocus={startCapture}
      onBlur={stopCapture}
      onKeyDown={handleKeyDown}
      disabled={disabled}
      aria-label={ariaLabel}
      spellCheck={false}
      className={cn(
        "h-10 w-full cursor-pointer rounded-lg border border-border/70 bg-background/60 px-3 text-center font-mono text-[15px] font-medium shadow-sm transition-colors outline-none select-none",
        "hover:border-border hover:bg-accent/40 focus-visible:border-ring focus-visible:ring-2 focus-visible:ring-ring/40",
        capturing &&
          "border-primary/60 bg-primary/5 text-primary ring-2 ring-primary/20",
        invalid &&
          "border-destructive/60 text-destructive ring-2 ring-destructive/20",
        "disabled:pointer-events-none disabled:opacity-50",
        className
      )}
    />
  )
}
