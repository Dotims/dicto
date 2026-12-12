import { BARS_PATH } from "./glyph";

/** Dicto's app tile, in the mascot's 151x165 box so the onboarding layout keeps its size. */
const HandyMascot = ({ className = "" }: { className?: string }) => {
  return (
    <svg
      viewBox="0 0 151 165"
      className={className}
      fill="none"
      xmlns="http://www.w3.org/2000/svg"
      aria-hidden="true"
    >
      <rect
        x="5.5"
        y="12.5"
        width="140"
        height="140"
        rx="32"
        className="fill-background-ui"
      />
      <path
        d={BARS_PATH}
        transform="translate(31.5 38.5) scale(1.375)"
        fill="#fff"
      />
    </svg>
  );
};

export default HandyMascot;
