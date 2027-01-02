import type { TradeRoute } from "./shared/api/types.ts";
import { el } from "./shared/dom.ts";
import { formatNumber, t, tCount } from "./shared/i18n.ts";
import type { Signal } from "./shared/signal.ts";
import { player, refreshPlayer } from "./features/accounts/player.ts";
import type { AppConfig } from "./features/appConfig/types.ts";
import type { MapScreen } from "./features/map/screen/mapScreen.ts";
import { NO_TRADE } from "./features/map/types.ts";
import type { Shell, Tab } from "./features/navigation/shell.ts";
import { runTrack } from "./features/runs/commands.ts";
import type { HistoryRun } from "./features/runs/history.ts";
import { historyScreen, RUN_LIST_ID, runDetail } from "./features/runs/historyScreen.ts";
import type { Track } from "./features/runs/types.ts";
import { standingsScreen } from "./features/standings/standingsScreen.ts";
import { routeCard } from "./features/trade/routeCard.ts";
import { tradeScreen } from "./features/trade/tradeScreen.ts";
import { trade } from "./features/trade/tradeState.ts";
import { youScreen } from "./features/you/youScreen.ts";
import { zonePicker } from "./features/you/zonePicker.ts";

export interface PanelOptions {
  readonly shell: Shell;
  readonly config: Signal<AppConfig>;
  readonly screen: MapScreen;
  readonly isPhone: boolean;
  readonly onSignIn: () => void;
  readonly onPlayerChanged: () => Promise<void>;
}

const WIDE_LAYOUT = matchMedia("(min-width: 760px)");
const PANEL_WIDTH = 400;

export class Panels {
  readonly #options: PanelOptions;
  #isRunActive = false;
  #opened = 0;
  #padding = "";

  constructor(options: PanelOptions) {
    this.#options = options;
    const { shell, config } = options;
    shell.tab.subscribe((tab) => {
      if (tab !== "map" && !this.#isRunActive) options.screen.map.setTrack([]);
      void this.#show(tab);
    });
    trade.subscribe(() => this.#tradeChanged());
    new ResizeObserver(() => this.#keepFocusVisible()).observe(shell.cards);
    config.subscribe(({ app, rules }) => {
      shell.setTabShown("trade", rules.trade.isOn && app.switches.showTradeRoutes);
      shell.setTabShown("standings", app.switches.showStandings);
      this.#tradeChanged();
    });
  }

  setRunActive(isActive: boolean): void {
    const { shell, screen } = this.#options;
    this.#isRunActive = isActive;
    document.body.classList.toggle("is-running", isActive);
    if (isActive) shell.tab.set("map");
    else screen.map.setTrack([]);
  }

  showLiveTrack(track: Track): void {
    const { map } = this.#options.screen;
    const position = track.at(-1)?.at(-1);
    map.setTrack(track);
    map.setPosition(position);
    this.#keepFocusVisible();
    map.followPosition();
  }

  openRoute(routeId: string): void {
    const route = trade.value?.routes.find((candidate) => candidate.routeId === routeId);
    if (route) this.#openRoute(route);
  }

  openRuns(): void {
    this.#options.shell.tab.set("runs");
  }

  refreshRuns(): void {
    const isListOpen = document.getElementById(RUN_LIST_ID) !== null;
    if (this.#options.shell.tab.value === "runs" && isListOpen) void this.#show("runs");
  }

  playerChanged(): void {
    const { shell } = this.#options;
    this.#showSummary();
    if (shell.tab.value === "you") void this.#show("you");
  }

  async #show(tab: Tab): Promise<void> {
    const { shell, screen } = this.#options;
    this.#keepFocusVisible();
    if (tab === "map") return;
    const request = ++this.#opened;
    const content = await this.#content(tab);
    if (request === this.#opened) shell.showPanel(content);
  }

  #keepFocusVisible(): void {
    const { shell, screen } = this.#options;
    const isWide = WIDE_LAYOUT.matches;
    const left = isWide && shell.tab.value !== "map" ? PANEL_WIDTH : 0;
    const bottom = isWide ? 0 : shell.cards.offsetHeight + (this.#isRunActive ? shell.run.offsetHeight : 0);
    const padding = `${bottom}:${left}`;
    if (padding === this.#padding) return;
    this.#padding = padding;
    screen.map.setPadding({ top: 0, right: 0, bottom, left });
  }

  async #content(tab: Exclude<Tab, "map">): Promise<HTMLElement> {
    const { config, isPhone, onSignIn, onPlayerChanged } = this.#options;
    if (tab === "trade") return this.#tradeContent();
    if (tab === "standings") return standingsScreen();
    if (tab === "runs") {
      return historyScreen({ canRecord: isPhone, onOpen: (run) => this.#openRun(run) });
    }
    return youScreen({
      me: player.value,
      config: config.value,
      isPhone,
      onChanged: async () => {
        await onPlayerChanged();
        if (!player.value) onSignIn();
      },
      onSignIn,
      onPickZone: () => this.#pickZone(),
    });
  }

  #tradeContent(): HTMLElement {
    const { config, shell, screen } = this.#options;
    return tradeScreen({
      trade: trade.value,
      config: config.value,
      onRoute: (route) => this.#openRoute(route),
      onBase: (hex) => {
        if (!WIDE_LAYOUT.matches) shell.tab.set("map");
        screen.map.showHex(hex);
      },
    });
  }

  #tradeChanged(): void {
    const { config, shell, screen } = this.#options;
    const { switches } = config.value.app;
    const shown = trade.value ?? NO_TRADE;
    const isShown = config.value.rules.trade.isOn && switches.showTradeRoutes;
    screen.map.setTrade({
      routes: isShown ? shown.routes : [],
      shipments: isShown && switches.showShipments ? shown.shipments : [],
    });
    if (shell.tab.value === "trade") void this.#show("trade");
  }

  #openRoute(route: TradeRoute): void {
    const { config, shell, screen } = this.#options;
    if (!trade.value) return;
    if (!WIDE_LAYOUT.matches) shell.tab.set("map");
    const card = routeCard(route, trade.value, config.value.rules.trade.minShipment);
    void screen.cards.open(card).then(() => {
      this.#keepFocusVisible();
      screen.map.showHexes(route.hexes.map(([cell]) => cell));
    });
  }

  #openRun(run: HistoryRun): void {
    const { shell, screen } = this.#options;
    const showTrack = async () => {
      const track = await runTrack(run.id).catch((): Track => []);
      const points = track.flat();
      if (points.length === 0 || this.#isRunActive) return;
      screen.map.setTrack(track);
      screen.map.showPoints(points);
    };
    const back = () => {
      screen.map.setTrack([]);
      void this.#show("runs");
    };
    if (WIDE_LAYOUT.matches) void showTrack();
    shell.showPanel(
      runDetail(
        run,
        () => {
          shell.tab.set("map");
          const title = el("p", {}, t("runs.past.trackShown"));
          void screen.cards.open([title], () => screen.map.setTrack([]));
          void showTrack();
        },
        back,
      ),
    );
  }

  #pickZone(): void {
    const { config, shell, screen } = this.#options;
    const { map, cards } = screen;
    const maxMeters = config.value.rules.privacy.maxZoneMeters;
    const zone = player.value?.privateZone ?? null;
    shell.tab.set("map");
    if (zone) map.showPoint([zone.longitude, zone.latitude]);
    const draw = () => map.setTrack([picker.circle()]);
    const picker = zonePicker(() => map.center, zone, maxMeters, draw, () => {
      cards.close();
      void refreshPlayer().then(() => shell.tab.set("you"));
    });
    const following = setInterval(draw, 50);
    void cards.open(picker.content, () => {
      clearInterval(following);
      map.setTrack([]);
    });
  }

  #showSummary(): void {
    const me = player.value;
    const { shell } = this.#options;
    if (!me) return shell.summary.replaceChildren();
    const facts = [
      tCount("standings.hexes", me.hexes),
      ...(me.rank ? [t("you.rank", { rank: formatNumber(me.rank) })] : []),
    ];
    const text = el("button", { type: "button", class: "summary-button" }, facts.join(" · "));
    text.addEventListener("click", () => shell.tab.set("you"));
    shell.summary.replaceChildren(text);
  }
}

export function mountPanels(options: PanelOptions): Panels {
  return new Panels(options);
}
