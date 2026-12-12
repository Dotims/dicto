import { BARS_PATH } from "./glyph";

/** The tray icon, matching src-tauri/resources/tray_*.png; uses currentColor like a macOS template image. */
type TrayIconState = "idle" | "recording" | "transcribing";

const PATHS: Record<TrayIconState, string> = {
  idle: BARS_PATH,
  recording:
    "M32 3a29 29 0 1 1 0 58a29 29 0 1 1 0-58zM32 9a23 23 0 1 0 0 46a23 23 0 1 0 0-46zM32 19a13 13 0 1 1 0 26a13 13 0 1 1 0-26z",
  transcribing:
    "M32 3a29 29 0 1 1 0 58a29 29 0 1 1 0-58zM20 27.5a4.5 4.5 0 1 0 0 9a4.5 4.5 0 1 0 0-9zM32 27.5a4.5 4.5 0 1 0 0 9a4.5 4.5 0 1 0 0-9zM44 27.5a4.5 4.5 0 1 0 0 9a4.5 4.5 0 1 0 0-9z",
};

const TrayIcon = ({
  state,
  size,
}: {
  state: TrayIconState;
  size: number | string;
}) => (
  <svg
    width={size}
    height={size}
    viewBox="0 0 64 64"
    className="fill-current"
    xmlns="http://www.w3.org/2000/svg"
  >
    <path fillRule="evenodd" d={PATHS[state]} />
  </svg>
);

export default TrayIcon;
