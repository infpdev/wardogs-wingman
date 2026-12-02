import type { KeyOption } from "@/components/key-dropdown"
import type { KeybindInfo } from "@/lib/commands"
import {
  setBobModifier,
  setDepositBinding,
  setForwardModifier,
  setGroundBinding,
  setHeliBinding,
  setPrimaryUseBinding,
} from "@/lib/commands"

export type BindingMap = Record<string, string>

export const DEFAULT_BINDINGS: BindingMap = {
  forward: "w",
  collective_raise: "Shift",
  forward_cancel_1: "Ctrl",
  forward_cancel_2: "s",
  forward_modifier: "Alt",
  deposit: "f",
  bob_modifier: "Alt",
  primary_use: "Left Mouse",
  logi_build: "F9",
  logi_ammo: "F10",
  logi_fuel: "F11",
  logi_mech: "F12",
}

export const MODIFIER_OPTIONS: KeyOption[] = [
  { value: "Alt", label: "Alt" },
  { value: "Ctrl", label: "Ctrl" },
  { value: "Shift", label: "Shift" },
]

export const MOUSE_OPTIONS: KeyOption[] = [
  { value: "Left Mouse", label: "Left Mouse" },
  { value: "Right Mouse", label: "Right Mouse" },
  { value: "Middle Mouse", label: "Middle Mouse" },
]

export const FKEY_OPTIONS: KeyOption[] = Array.from(
  { length: 12 },
  (_, index) => {
    const key = `F${index + 1}`
    return { value: key, label: key }
  }
)

export const LOGISTICS_ROWS = [
  { name: "logi_build", label: "Build", hint: "Buildables" },
  { name: "logi_ammo", label: "Ammo", hint: "Mortar / CIWS Ammo" },
  { name: "logi_fuel", label: "Fuel", hint: "Vehicle / Drill Fuel" },
  { name: "logi_mech", label: "Mechanical", hint: "Repair / Stingray" },
]

export function persistBinding(name: string, value: string) {
  switch (name) {
    case "collective_raise":
    case "forward_cancel_1":
      return setHeliBinding(name, value)
    case "forward":
    case "forward_cancel_2":
      return setGroundBinding(name, value)
    case "forward_modifier":
      return setForwardModifier(value)
    case "deposit":
      return setDepositBinding(value)
    case "bob_modifier":
      return setBobModifier(value)
    case "primary_use":
      return setPrimaryUseBinding(value)
    default:
      return Promise.reject(new Error(`Unsupported binding: ${name}`))
  }
}

export function toBindingMap(keybinds: KeybindInfo[]): BindingMap {
  const bindings: BindingMap = {}
  for (const binding of keybinds) {
    bindings[binding.name] = binding.key
  }
  return bindings
}

export function differsFromDefault(
  current: string | undefined,
  defaultValue: string | undefined
) {
  return (
    current !== undefined &&
    defaultValue !== undefined &&
    current.toUpperCase() !== defaultValue.toUpperCase()
  )
}
