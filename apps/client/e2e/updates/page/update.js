const UPDATE_SERVER = navigator.userAgent.includes("Android")
  ? "http://10.0.2.2:4174"
  : "http://127.0.0.1:4174";

async function update() {
  const { Channel, invoke } = window.__TAURI__.core;
  const found = await invoke("find_update");
  if (!found) return "current";
  await invoke("install_update", { onProgress: new Channel() });
  return "installing";
}

const result = await update().catch((error) => `failed: ${error?.message ?? error}`);
document.getElementById("result").textContent = result;
console.log(`Update test: ${result}`);
await fetch(`${UPDATE_SERVER}/report?result=${encodeURIComponent(result)}`, { mode: "no-cors" });
