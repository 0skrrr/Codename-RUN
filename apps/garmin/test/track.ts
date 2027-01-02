const HEADER_BYTES = 18;
const POINT_BYTES = 10;

export interface TrackHeader {
  segmentIndex: number;
  startedAtSeconds: number;
  pointCount: number;
}

export function readTrackHeader(content: Record<string, unknown>): TrackHeader {
  const bytes = Buffer.from(String(content["track"]), "base64");
  return {
    segmentIndex: bytes.readUInt8(1),
    startedAtSeconds: bytes.readInt32BE(2),
    pointCount: (bytes.length - HEADER_BYTES) / POINT_BYTES,
  };
}
