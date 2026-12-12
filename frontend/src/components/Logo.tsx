/** Logo mark (speech bubble = train front), see docs/plan/original/logo. Decorative. */
export function LogoMark({ className = "logo__mark" }: { className?: string }) {
  return (
    <svg className={className} viewBox="0 0 64 64" aria-hidden="true" focusable="false">
      <rect width="64" height="64" rx="14" fill="#151515" />
      <path fill="#FF5A1F" d="M22 11H42A9 9 0 0 1 51 20V35A9 9 0 0 1 42 44H31L19 53L21.5 44H22A9 9 0 0 1 13 35V20A9 9 0 0 1 22 11Z" />
      <rect x="19" y="17" width="11" height="10" rx="2.5" fill="#151515" />
      <rect x="34" y="17" width="11" height="10" rx="2.5" fill="#151515" />
      <circle cx="22.5" cy="36" r="2.5" fill="#151515" />
      <circle cx="41.5" cy="36" r="2.5" fill="#151515" />
    </svg>
  );
}

/** Sun symbol for positive stories ("Lichtblick"). Decorative. */
export function Sun({ size = 40 }: { size?: number }) {
  const rays = [0, 45, 90, 135, 180, 225, 270, 315];
  return (
    <svg width={size} height={size} viewBox="0 0 44 44" aria-hidden="true" focusable="false">
      <g stroke="#F2B705" strokeWidth="3" strokeLinecap="round">
        {rays.map((a) => (
          <line key={a} x1="22" y1="4" x2="22" y2="9" transform={`rotate(${a} 22 22)`} />
        ))}
      </g>
      <circle cx="22" cy="22" r="8.5" fill="#F2B705" />
    </svg>
  );
}
