export type KeyLike = {
  key: string
  code: string
  location: number
}

const KEY_LABELS: Record<string, string> = {
  ALT: "Alt",
  LALT: "Alt",
  "LEFT ALT": "Alt",
  RALT: "Right Alt",
  "RIGHT ALT": "Right Alt",
  CTRL: "Ctrl",
  LCTRL: "Ctrl",
  "LEFT CTRL": "Ctrl",
  "LEFT CONTROL": "Ctrl",
  RCTRL: "Right Ctrl",
  "RIGHT CTRL": "Right Ctrl",
  "RIGHT CONTROL": "Right Ctrl",
  SHIFT: "Shift",
  LSHIFT: "Shift",
  "LEFT SHIFT": "Shift",
  RSHIFT: "Right Shift",
  "RIGHT SHIFT": "Right Shift",
  ESC: "Esc",
  ESCAPE: "Esc",
  SPACE: "Space",
  ENTER: "Enter",
  TAB: "Tab",
  BACKSPACE: "Backspace",
  CAPSLOCK: "Caps Lock",
  UP: "Up",
  DOWN: "Down",
  LEFT: "Left",
  RIGHT: "Right",
  "LEFT MOUSE": "Left Mouse",
  "RIGHT MOUSE": "Right Mouse",
  "MIDDLE MOUSE": "Middle Mouse",
  LEFTBUTTON: "Left Mouse",
  RIGHTBUTTON: "Right Mouse",
  MIDDLEBUTTON: "Middle Mouse",
}

/** Converts a backend key name such as `LSHIFT` or `w` into a readable label. */
export function formatKeyLabel(value: string) {
  const trimmed = value.trim()

  if (!trimmed) {
    return "—"
  }

  const upper = trimmed.toUpperCase()

  if (KEY_LABELS[upper]) {
    return KEY_LABELS[upper]
  }

  if (/^F([1-9]|1[0-2])$/.test(upper)) {
    return upper
  }

  if (trimmed.length === 1) {
    return trimmed.toUpperCase()
  }

  return trimmed
}

/** Maps a browser keyboard event to a name accepted by `named_key_to_scancode`. */
export function keyboardEventToBinding(event: KeyLike): string | null {
  const { key, code, location } = event

  if (/^F([1-9]|1[0-2])$/.test(key)) {
    return key.toUpperCase()
  }

  if (/^Key[A-Z]$/.test(code)) {
    return code.slice(3)
  }

  if (/^Digit[0-9]$/.test(code)) {
    return code.slice(5)
  }

  switch (key) {
    case " ":
      return "SPACE"
    case "Escape":
      return "ESC"
    case "Enter":
      return "ENTER"
    case "Tab":
      return "TAB"
    case "Backspace":
      return "BACKSPACE"
    case "CapsLock":
      return "CAPSLOCK"
    case "ArrowUp":
      return "UP"
    case "ArrowDown":
      return "DOWN"
    case "ArrowLeft":
      return "LEFT"
    case "ArrowRight":
      return "RIGHT"
    case "Control":
      return location === 2 ? "RCTRL" : "LCTRL"
    case "Shift":
      return location === 2 ? "RSHIFT" : "LSHIFT"
    case "Alt":
      return location === 2 ? "RALT" : "LALT"
    default:
      return null
  }
}

/** Keeps a custom backend value visible when it is not one of the preset options. */
export function withCurrentOption<T extends { value: string; label: string }>(
  options: T[],
  current: string
): T[] {
  const label = formatKeyLabel(current)

  if (options.some((option) => option.value === label)) {
    return options
  }

  return [{ value: label, label } as T, ...options]
}
