import { encode } from 'uqr';

interface TotpQrCodeProps {
  uri: string;
  label: string;
}

/** QR code em SVG, desenhado com os tokens do tema, sem `data:` URL nem HTML injetado. */
export function TotpQrCode({ uri, label }: TotpQrCodeProps) {
  const { data, size } = encode(uri, { ecc: 'M', border: 2 });
  const modules = data
    .flatMap((row, y) => row.map((on, x) => (on ? `M${String(x)} ${String(y)}h1v1h-1z` : '')))
    .join('');
  return (
    <svg
      role="img"
      aria-label={label}
      viewBox={`0 0 ${String(size)} ${String(size)}`}
      shapeRendering="crispEdges"
      width="192"
      height="192"
    >
      <rect width={size} height={size} fill="var(--surface)" />
      <path d={modules} fill="var(--text)" />
    </svg>
  );
}
