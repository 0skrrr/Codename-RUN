const SERVER_BUILD_PATH = "../health";

export function reloadForNewVersion(): void {
  let loadedBuild: string | null = null;
  const check = async () => {
    const build = await serverBuild();
    if (!build) return;
    const isTyping = document.activeElement instanceof HTMLInputElement;
    if (loadedBuild && build !== loadedBuild && !isTyping) location.reload();
    loadedBuild ??= build;
  };
  void check();
  document.addEventListener("visibilitychange", () => {
    if (!document.hidden) void check();
  });
}

async function serverBuild(): Promise<string | null> {
  try {
    const response = await fetch(new URL(SERVER_BUILD_PATH, document.baseURI));
    return response.ok ? await response.text() : null;
  } catch {
    return null;
  }
}
