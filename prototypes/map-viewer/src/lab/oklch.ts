export interface Oklch {
  lightness: number;
  chroma: number;
  hue: number;
}

type Triple = [number, number, number];

const DEGREES_PER_RADIAN = 180 / Math.PI;
const FULL_TURN_DEGREES = 360;
const MAX_CHANNEL = 255;
const GAMUT_TOLERANCE = 0.0005;
const CHROMA_STEP = 0.97;
const SMALLEST_CHROMA = 0.001;

export function hexToOklch(hex: string): Oklch {
  const [red, green, blue] = [1, 3, 5].map((start) => toLinear(parseInt(hex.slice(start, start + 2), 16) / MAX_CHANNEL)) as Triple;
  const long = Math.cbrt(0.4122214708 * red + 0.5363325363 * green + 0.0514459929 * blue);
  const medium = Math.cbrt(0.2119034982 * red + 0.6806995451 * green + 0.1073969566 * blue);
  const short = Math.cbrt(0.0883024619 * red + 0.2817188376 * green + 0.6299787005 * blue);
  const greenRed = 1.9779984951 * long - 2.428592205 * medium + 0.4505937099 * short;
  const blueYellow = 0.0259040371 * long + 0.7827717662 * medium - 0.808675766 * short;
  return {
    lightness: 0.2104542553 * long + 0.793617785 * medium - 0.0040720468 * short,
    chroma: Math.hypot(greenRed, blueYellow),
    hue: normalizeHue(Math.atan2(blueYellow, greenRed) * DEGREES_PER_RADIAN),
  };
}

export function oklchToHex({ lightness, chroma, hue }: Oklch): string {
  const safeLightness = Math.min(1, Math.max(0, lightness));
  let fittingChroma = Math.max(0, chroma);
  let channels = linearChannels(safeLightness, fittingChroma, hue);
  while (!isDisplayable(channels) && fittingChroma > SMALLEST_CHROMA) {
    fittingChroma *= CHROMA_STEP;
    channels = linearChannels(safeLightness, fittingChroma, hue);
  }
  return `#${channels.map(channelToHex).join("")}`;
}

export function normalizeHue(hue: number): number {
  return ((hue % FULL_TURN_DEGREES) + FULL_TURN_DEGREES) % FULL_TURN_DEGREES;
}

export function hueDistance(first: number, second: number): number {
  const difference = normalizeHue(first - second);
  return Math.min(difference, FULL_TURN_DEGREES - difference);
}

function linearChannels(lightness: number, chroma: number, hue: number): Triple {
  const greenRed = chroma * Math.cos(hue / DEGREES_PER_RADIAN);
  const blueYellow = chroma * Math.sin(hue / DEGREES_PER_RADIAN);
  const long = (lightness + 0.3963377774 * greenRed + 0.2158037573 * blueYellow) ** 3;
  const medium = (lightness - 0.1055613458 * greenRed - 0.0638541728 * blueYellow) ** 3;
  const short = (lightness - 0.0894841775 * greenRed - 1.291485548 * blueYellow) ** 3;
  return [
    4.0767416621 * long - 3.3077115913 * medium + 0.2309699292 * short,
    -1.2684380046 * long + 2.6097574011 * medium - 0.3413193965 * short,
    -0.0041960863 * long - 0.7034186147 * medium + 1.707614701 * short,
  ];
}

function isDisplayable(channels: Triple): boolean {
  return channels.every((channel) => channel >= -GAMUT_TOLERANCE && channel <= 1 + GAMUT_TOLERANCE);
}

function toLinear(channel: number): number {
  return channel <= 0.04045 ? channel / 12.92 : ((channel + 0.055) / 1.055) ** 2.4;
}

function channelToHex(linear: number): string {
  const clamped = Math.min(1, Math.max(0, linear));
  const encoded = clamped <= 0.0031308 ? clamped * 12.92 : 1.055 * clamped ** (1 / 2.4) - 0.055;
  return Math.round(encoded * MAX_CHANNEL)
    .toString(16)
    .padStart(2, "0");
}
