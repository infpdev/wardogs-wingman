import { trackedInvoke } from "./tauri"

export interface KeybindInfo {
  name: string
  label: string
  key: string
  kind: string
}

export const getKeybinds = () => trackedInvoke<KeybindInfo[]>("get_keybinds")

export const getDefaultKeybinds = () =>
  trackedInvoke<KeybindInfo[]>("get_default_keybinds")

export const resetBinding = (name: string) =>
  trackedInvoke<KeybindInfo[]>("reset_binding", { name })

export const setHeliBinding = (name: string, key: string) =>
  trackedInvoke("set_heli_binding", { name, key })

export const setGroundBinding = (name: string, key: string) =>
  trackedInvoke("set_ground_binding", { name, key })

export const setForwardModifier = (key: string) =>
  trackedInvoke("set_forward_modifier", { key })

export const setBobModifier = (key: string) =>
  trackedInvoke("set_bob_modifier", { key })

export const setDepositBinding = (key: string) =>
  trackedInvoke("set_deposit_binding", { key })

export const setLogiBinding = (name: string, key: string) =>
  trackedInvoke<KeybindInfo[]>("set_logi_binding", { name, key })

export const toggleBuyTwice = () => trackedInvoke<boolean>("toggle_buy_twice")

export const getBuyTwice = () => trackedInvoke<boolean>("get_buy_twice")

export const setOverlayExpanded = (expanded: boolean) =>
  trackedInvoke<void>("set_overlay_expanded", { expanded })

export const showMainWindow = () => trackedInvoke<void>("show_main_window")

export const setPrimaryUseBinding = (button: string) =>
  trackedInvoke("set_primary_use_binding", { button })

export const setInputCapture = (active: boolean) =>
  trackedInvoke("set_input_capture", { active })
