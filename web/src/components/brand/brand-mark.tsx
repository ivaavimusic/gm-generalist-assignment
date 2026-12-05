/** The General Machines mark, drawn from its three blocks. Its colour is the `--brand` token (green on light, pale on dark). */
export function BrandMark({ className }: { className?: string }) {
  return (
    <svg viewBox="0 0 770 483" className={className} role="img" aria-label="General Machines">
      <path d="M45 0H338V150H136A8 8 0 0 0 128 158V297A8 8 0 0 0 136 305H338V483H45A45 45 0 0 1 0 438V45A45 45 0 0 1 45 0Z" />
      <path d="M338 150H470A10 10 0 0 1 480 160V305H338Z" />
      <path d="M480 305H625V162A12 12 0 0 1 637 150H748A22 22 0 0 1 770 172V453A30 30 0 0 1 740 483H480Z" />
    </svg>
  );
}
