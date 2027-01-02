export type ThemeMode = "light" | "dark";
export type ThemeChoice = ThemeMode | "auto";

export interface UiTheme {
  readonly background: string;
  readonly surface: string;
  readonly surfaceRaised: string;
  readonly text: string;
  readonly mutedText: string;
  readonly accent: string;
  readonly onAccent: string;
  readonly line: string;
  readonly danger: string;
  readonly success: string;
  readonly warning: string;
  readonly cornerRadius: number;
  readonly fontScale: number;
}

export interface MapTheme {
  readonly ground: {
    readonly background: string;
    readonly forest: string;
    readonly green: string;
    readonly built: string;
    readonly water: string;
    readonly open: string;
    readonly roadColor: string;
    readonly roadWidth: number;
    readonly pathColor: string;
    readonly tileScale: number;
    readonly tileRounding: number;
  };
  readonly you: {
    readonly color: string;
    readonly fillOpacity: number;
    readonly borderWidth: number;
  };
  readonly rivals: {
    readonly colors: readonly string[];
    readonly fillOpacity: number;
    readonly borderWidth: number;
  };
  readonly territory: { readonly glowWidth: number };
  readonly trade: {
    readonly color: string;
    readonly outline: string;
    readonly minSize: number;
    readonly maxSize: number;
    readonly othersOpacity: number;
    readonly packetSpeed: number;
  };
}

export interface ModeTheme {
  readonly ui: UiTheme;
  readonly map: MapTheme;
}

export interface AppTheme {
  readonly mode: ThemeChoice;
  readonly light: ModeTheme;
  readonly dark: ModeTheme;
}
