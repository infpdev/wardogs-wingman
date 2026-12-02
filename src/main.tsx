import { StrictMode } from "react"
import { createRoot } from "react-dom/client"

import "./index.css"
import App from "./App.tsx"
import { ThemeProvider } from "@/components/theme-provider.tsx"
import { ExternalLinkGuard } from "./components/external-link-guard.tsx"
import { getCurrentWindow } from "@tauri-apps/api/window"
import { isTauri } from "@/lib/tauri"

const isOverlayWindow = isTauri() && getCurrentWindow().label === "overlay"
document.documentElement.classList.toggle("overlay-window", isOverlayWindow)
document.documentElement.classList.toggle(
  "main-window",
  isTauri() && !isOverlayWindow
)

if (import.meta.env.DEV) {
  getCurrentWindow().setIcon("/icon.png")
}

createRoot(document.getElementById("root")!).render(
  <StrictMode>
    <ThemeProvider>
      <ExternalLinkGuard />
      <div
        data-ui-scroll-container
        onContextMenu={(event) => event.preventDefault()}
      >
        <App />
      </div>
    </ThemeProvider>
  </StrictMode>
)
