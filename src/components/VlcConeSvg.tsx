import React from "react";

interface VlcConeSvgProps {
  size?: number;
  glow?: boolean;
  className?: string;
}

export const VlcConeSvg: React.FC<VlcConeSvgProps> = ({
  size = 110,
  glow = true,
  className = "",
}) => {
  const gradId = React.useId();
  return (
    <svg
      width={size}
      height={size}
      viewBox="0 0 160 160"
      fill="none"
      xmlns="http://www.w3.org/2000/svg"
      className={className}
      style={
        glow
          ? { filter: "drop-shadow(0 12px 26px rgba(255, 118, 22, 0.36))" }
          : undefined
      }
    >
      <defs>
        <linearGradient id={`${gradId}-orange`} x1="35" y1="16" x2="128" y2="138" gradientUnits="userSpaceOnUse">
          <stop offset="0%" stopColor="#FFB057" />
          <stop offset="35%" stopColor="#FF7A18" />
          <stop offset="100%" stopColor="#D94B00" />
        </linearGradient>
        <linearGradient id={`${gradId}-white`} x1="45" y1="45" x2="115" y2="115" gradientUnits="userSpaceOnUse">
          <stop offset="0%" stopColor="#FFFFFF" />
          <stop offset="55%" stopColor="#ECEFF4" />
          <stop offset="100%" stopColor="#C4C9D4" />
        </linearGradient>
        <linearGradient id={`${gradId}-base`} x1="24" y1="115" x2="136" y2="144" gradientUnits="userSpaceOnUse">
          <stop offset="0%" stopColor="#FF973B" />
          <stop offset="50%" stopColor="#EB6207" />
          <stop offset="100%" stopColor="#B83D00" />
        </linearGradient>
        <linearGradient id={`${gradId}-shine`} x1="65" y1="18" x2="90" y2="122" gradientUnits="userSpaceOnUse">
          <stop offset="0%" stopColor="rgba(255,255,255,0.52)" />
          <stop offset="100%" stopColor="rgba(255,255,255,0)" />
        </linearGradient>
      </defs>

      {/* Shadow */}
      <ellipse cx="80" cy="137" rx="54" ry="12" fill="rgba(0,0,0,0.45)" />

      {/* Base plate */}
      <path
        d="M28 118 C25 123, 27 129, 34 132 L72 141 C77 142, 83 142, 88 141 L126 132 C133 129, 135 123, 132 118 L112 108 L48 108 Z"
        fill={`url(#${gradId}-base)`}
        stroke="rgba(255,190,120,0.35)"
        strokeWidth="1.2"
      />

      {/* Cone body */}
      <path
        d="M71 21 C73 16, 87 16, 89 21 L115 117 C115 124, 99 128, 80 128 C61 128, 45 124, 45 117 Z"
        fill={`url(#${gradId}-orange)`}
      />

      {/* Upper white stripe */}
      <path
        d="M62.5 52 C74 56, 86 56, 97.5 52 L102 68 C87 73, 73 73, 58 68 Z"
        fill={`url(#${gradId}-white)`}
      />

      {/* Lower white stripe */}
      <path
        d="M53.5 85 C71 91, 89 91, 106.5 85 L111 102 C91 109, 69 109, 49 102 Z"
        fill={`url(#${gradId}-white)`}
      />

      {/* Specular left highlight */}
      <path
        d="M73 22 L53 116 C59 119, 65 121, 70 121 L77 22 Z"
        fill={`url(#${gradId}-shine)`}
      />
    </svg>
  );
};
