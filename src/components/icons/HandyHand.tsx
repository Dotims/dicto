import { BARS_PATH } from "./glyph";

/** Dicto's mark in the text color; kept under its upstream name so callers stay untouched. */
const HandyHand = ({
  width,
  height,
}: {
  width?: number | string;
  height?: number | string;
  // The sidebar passes a className for its icons; the mark ignores it.
  className?: string;
}) => (
  <svg
    width={width || 126}
    height={height || 135}
    viewBox="0 0 64 64"
    className="fill-text"
    xmlns="http://www.w3.org/2000/svg"
  >
    <path d={BARS_PATH} />
  </svg>
);

export default HandyHand;
