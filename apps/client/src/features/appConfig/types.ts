import type { AppTheme } from "../../shared/theme/types.ts";

export type LocalizedText = Readonly<Record<string, string>>;

export interface AppConfig {
  readonly revision: number;
  readonly theme: AppTheme;
  readonly app: {
    readonly brand: { readonly name: string; readonly tagline: LocalizedText };
    readonly switches: {
      readonly recordingEnabled: boolean;
      readonly uploadsEnabled: boolean;
      readonly showTradeRoutes: boolean;
      readonly showStandings: boolean;
      readonly showShipments: boolean;
      readonly watchEnabled: boolean;
    };
    readonly announcement: {
      readonly isShown: boolean;
      readonly level: "info" | "warning";
      readonly text: LocalizedText;
      readonly untilMs: number | null;
    };
    readonly maintenance: { readonly isOn: boolean; readonly text: LocalizedText };
  };
  readonly rules: {
    readonly runs: { readonly minDistanceMeters: number; readonly isAccountRequired: boolean };
    readonly hexes: { readonly maxStrength: number };
    readonly rides: { readonly isOn: boolean };
    readonly bases: { readonly isOn: boolean; readonly requiredHexes: number };
    readonly trade: { readonly isOn: boolean; readonly minShipment: number };
    readonly holidays: { readonly isOn: boolean };
    readonly privacy: { readonly maxZoneMeters: number };
  };
  readonly texts: Readonly<Record<string, Readonly<Record<string, string>>>>;
}
