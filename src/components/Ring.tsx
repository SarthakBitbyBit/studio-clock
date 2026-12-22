interface RingProps {
  /** 0 to 1 progress fill. */
  progress: number;
  /** Centered numeric/text value inside the ring. */
  value: string | number;
  size?: number;
  strokeWidth?: number;
  className?: string;
}

export function Ring({
  progress,
  value,
  size = 64,
  strokeWidth = 4,
  className = '',
}: RingProps) {
  const clamped = Math.max(0, Math.min(1, Number.isFinite(progress) ? progress : 0));
  const radius = (size - strokeWidth) / 2;
  const circumference = 2 * Math.PI * radius;
  const dashOffset = circumference * (1 - clamped);
  const center = size / 2;

  return (
    <div
      className={`relative inline-flex shrink-0 items-center justify-center ${className}`}
      style={{ width: size, height: size }}
    >
      <svg
        width={size}
        height={size}
        viewBox={`0 0 ${size} ${size}`}
        className="-rotate-90"
        aria-hidden="true"
      >
        <circle
          cx={center}
          cy={center}
          r={radius}
          fill="none"
          stroke="#2C2C30"
          strokeWidth={strokeWidth}
        />
        {clamped > 0 && (
          <circle
            cx={center}
            cy={center}
            r={radius}
            fill="none"
            stroke="#FFFFFF"
            strokeWidth={strokeWidth}
            strokeLinecap="round"
            strokeDasharray={circumference}
            strokeDashoffset={dashOffset}
            className="transition-[stroke-dashoffset] duration-300 ease-out"
          />
        )}
      </svg>
      <span
        className="tabular-nums absolute inset-0 flex items-center justify-center font-semibold tracking-tight text-white"
        style={{ fontSize: size >= 60 ? 22 : size >= 46 ? 17 : 13 }}
      >
        {value}
      </span>
    </div>
  );
}
