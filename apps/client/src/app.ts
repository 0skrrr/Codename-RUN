import { isWebsite } from "./shared/api/backend.ts";
import { isPlaying, isSessionEnded } from "./shared/connection.ts";
import { language, t, useChangedTexts } from "./shared/i18n.ts";
import type { Signal } from "./shared/signal.ts";
import { keepPlayerFresh, leaveEndedSession, player, refreshPlayer } from "./features/accounts/player.ts";
import { openWelcome } from "./features/accounts/welcome.ts";
import { loadAppConfig } from "./features/appConfig/appConfig.ts";
import { followTheme } from "./features/appConfig/appearance.ts";
import { mountCovers, mountNotices } from "./features/appConfig/notices.ts";
import { reloadForNewVersion } from "./features/appConfig/websiteVersion.ts";
import type { AppConfig } from "./features/appConfig/types.ts";
import { openMapScreen } from "./features/map/screen/mapScreen.ts";
import { mountShell } from "./features/navigation/shell.ts";
import { runStatus } from "./features/runs/commands.ts";
import { RunScreen } from "./features/runs/runScreen.ts";
import type { RunStatus } from "./features/runs/types.ts";
import { keepUploading, uploadWaitingRuns } from "./features/runs/uploads.ts";
import { keepTradeFresh, refreshTrade, trade } from "./features/trade/tradeState.ts";
import { mountPanels } from "./panels.ts";

const RESULT_CHECK_MS = 5000;
const IDLE: RunStatus = { phase: "idle", hasPosition: false, stats: null, plan: null };

export async function startApp(): Promise<void> {
  const config = await loadAppConfig();
  useChangedTexts(config.value.texts);
  const theme = followTheme(config);
  document.documentElement.lang = language;
  const status = await runStatus().catch(() => IDLE);
  const isPhone = status.phase !== "unsupported";
  const shell = mountShell(document.getElementById("app") as HTMLElement);
  const run: { screen: RunScreen | null } = { screen: null };
  const isRunActive = () => run.screen?.isActive ?? false;
  followBrand(config, isRunActive);
  mountNotices(shell.notices, config, isRunActive);
  mountCovers(config, isRunActive);

  const screen = await openMapScreen({
    shell,
    config,
    theme,
    canLocate: isPhone || isWebsite,
    onRouteTap: (routeId) => panels.openRoute(routeId),
  });
  const panels = mountPanels({ shell, config, screen, isPhone, onSignIn, onPlayerChanged });

  function onSignIn(): void {
    welcome(null);
  }

  async function onPlayerChanged(): Promise<void> {
    trade.set(null);
    await refresh();
  }

  async function refresh(): Promise<void> {
    await refreshPlayer();
    await Promise.all([screen.board.refresh(), refreshTrade()]);
  }

  async function showNewResults(): Promise<void> {
    await refresh();
    panels.refreshRuns();
  }

  function welcome(notice: string | null): void {
    openWelcome({ config: config.value, notice, onDone: () => void refresh() });
  }

  if (isPhone) {
    run.screen = new RunScreen({
      container: shell.run,
      config,
      status,
      onActiveChange: (isActive) => panels.setRunActive(isActive),
      onTrack: (track) => panels.showLiveTrack(track),
      onFinished: () => {
        panels.openRuns();
        void uploadWaitingRuns().then(showNewResults);
        setTimeout(() => void showNewResults(), RESULT_CHECK_MS);
      },
    });
    keepUploading();
  }
  isSessionEnded.subscribe((isEnded) => {
    if (isEnded) void leaveEndedSession().then(() => welcome(t("welcome.sessionEnded")));
  });
  player.subscribe(() => panels.playerChanged());
  if (isWebsite) reloadForNewVersion();
  keepPlayerFresh();
  keepTradeFresh(() => config.value.rules.trade.isOn);
  await refresh();
  if (!isPlaying.value) welcome(null);
}

function followBrand(config: Signal<AppConfig>, isRunActive: () => boolean): void {
  const startedWith = JSON.stringify(config.value.texts);
  config.subscribe(({ app, texts }) => {
    document.title = app.brand.name;
    const isTyping = document.activeElement instanceof HTMLInputElement;
    const isChanged = JSON.stringify(texts) !== startedWith;
    if (isChanged && !isTyping && !isRunActive()) location.reload();
  });
}
