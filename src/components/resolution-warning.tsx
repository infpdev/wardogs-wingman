import { useState } from "react"

const STORAGE_KEY = "wingman.hide-non-16-9-warning"
const RESOLUTION_ISSUE_URL =
  "https://github.com/infpdev/wardogs-wingman/issues/new?template=resolution_support.md"
const SIXTEEN_BY_NINE = 16 / 9
const ASPECT_RATIO_TOLERANCE = 0.01

type InitialWarningState = {
  open: boolean
  resolution: { width: number; height: number }
  remember: boolean
  storageAvailable: boolean
}

function getInitialWarningState(): InitialWarningState {
  const width = window.screen.width
  const height = window.screen.height
  let remember = false
  let storageAvailable = false

  try {
    remember = window.localStorage.getItem(STORAGE_KEY) === "true"
    storageAvailable = true
  } catch (error) {
    console.warn("Could not read the resolution warning preference:", error)
  }

  const aspectRatio = height > 0 ? width / height : 0
  const isSixteenByNine =
    Math.abs(aspectRatio - SIXTEEN_BY_NINE) <= ASPECT_RATIO_TOLERANCE

  return {
    open: !isSixteenByNine && !remember,
    resolution: { width, height },
    remember,
    storageAvailable,
  }
}

export function ResolutionWarning() {
  const [state, setState] = useState(getInitialWarningState)

  if (!state.open) {
    return null
  }

  const handleRememberChange = (checked: boolean) => {
    try {
      if (checked) {
        window.localStorage.setItem(STORAGE_KEY, "true")
      } else {
        window.localStorage.removeItem(STORAGE_KEY)
      }
      setState((current) => ({ ...current, remember: checked }))
    } catch (error) {
      console.error("Could not save the resolution warning preference:", error)
      setState((current) => ({
        ...current,
        remember: false,
        storageAvailable: false,
      }))
    }
  }

  const issueUrl = new URL(RESOLUTION_ISSUE_URL)
  issueUrl.searchParams.set(
    "title",
    `Add support for ${state.resolution.width}x${state.resolution.height}`
  )

  return (
    <div
      className="fixed inset-0 z-70 flex items-center justify-center bg-black/50 p-5 backdrop-blur-sm"
      onMouseDown={(event) => event.stopPropagation()}
    >
      <section
        role="alertdialog"
        aria-modal="true"
        aria-labelledby="resolution-warning-title"
        aria-describedby="resolution-warning-description"
        className="w-full max-w-md rounded-xl border border-border/70 bg-popover p-5 text-popover-foreground shadow-2xl"
      >
        <h2 id="resolution-warning-title" className="text-base font-semibold">
          Screen resolution may not be supported
        </h2>
        <p
          id="resolution-warning-description"
          className="mt-2 text-sm leading-relaxed text-muted-foreground"
        >
          Your screen is {state.resolution.width}x{state.resolution.height}.
          Logistics macros might not work properly at this resolution. If you’d
          like support for this resolution, please suggest it on GitHub and
          include a full-screen screenshot of the logistics menu.
        </p>

        {state.storageAvailable && (
          <label className="mt-4 flex cursor-pointer items-center gap-2 text-xs text-muted-foreground">
            <input
              type="checkbox"
              checked={state.remember}
              onChange={(event) =>
                handleRememberChange(event.currentTarget.checked)
              }
              className="size-3.5 accent-primary"
            />
            Do not show again
          </label>
        )}

        <div className="mt-5 flex justify-end gap-2">
          <a
            href={issueUrl.toString()}
            target="_blank"
            rel="noreferrer"
            className="inline-flex h-9 cursor-pointer items-center rounded-md border border-border px-3 text-xs font-medium transition-colors hover:bg-accent"
          >
            Suggest on GitHub
          </a>
          <button
            type="button"
            onClick={() => setState((current) => ({ ...current, open: false }))}
            className="h-9 cursor-pointer rounded-md bg-primary px-4 text-xs font-medium text-primary-foreground transition-colors hover:bg-primary/80"
          >
            OK
          </button>
        </div>
      </section>
    </div>
  )
}
