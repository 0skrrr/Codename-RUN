const SVG = "http://www.w3.org/2000/svg";

const PATHS = {
  map: "M12 2.5 20 7v10l-8 4.5L4 17V7Zm0 5.2L8.3 9.8v4.4l3.7 2.1 3.7-2.1V9.8Z",
  runs: "M4 19.5c5 0 3-7 8-7s3-8 8-8M4 19.5h.01M20 4.5h.01",
  trade: "M3 8.5h15l-3.5-3.5M21 15.5H6L9.5 19",
  standings: "M4 20v-6h5v6M9.5 20V5h5v15M15 20v-9h5v9",
  you: "M12 12a4 4 0 1 0 0-8 4 4 0 0 0 0 8ZM4.5 20.5c1-4 4-5.5 7.5-5.5s6.500 1.500 7.500 5.500",
  close: "M6 6l12 12M18 6 6 18",
  back: "M15 5l-7 7 7 7",
  plus: "M12 5v14M5 12h14",
  minus: "M5 12h14",
  locate: "M12 3v3M12 18v3M3 12h3M18 12h3M12 17a5 5 0 1 0 0-10 5 5 0 0 0 0 10Z",
} as const;

export type Icon = keyof typeof PATHS;

export function icon(name: Icon): SVGSVGElement {
  const svg = document.createElementNS(SVG, "svg");
  svg.setAttribute("viewBox", "0 0 24 24");
  svg.setAttribute("aria-hidden", "true");
  svg.classList.add("icon");
  const path = document.createElementNS(SVG, "path");
  path.setAttribute("d", PATHS[name]);
  svg.append(path);
  return svg;
}
