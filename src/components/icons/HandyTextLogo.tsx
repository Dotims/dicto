import { APP_NAME } from "@/lib/brand";

const HandyTextLogo = ({
  width,
  height,
  className,
}: {
  width?: number;
  height?: number;
  className?: string;
}) => {
  return (
    <svg
      width={width}
      height={height}
      className={className}
      viewBox="0 0 930 328"
      fill="none"
      xmlns="http://www.w3.org/2000/svg"
      role="img"
      aria-label={APP_NAME}
    >
      <text
        x="465"
        y="250"
        textAnchor="middle"
        fontFamily="var(--font-display)"
        fontSize="270"
        fontWeight="800"
        letterSpacing="-6"
        className="logo-primary"
      >
        {APP_NAME}
      </text>
    </svg>
  );
};

export default HandyTextLogo;
