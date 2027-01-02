const UPDATE_SERVER = navigator.userAgent.includes("Android")
  ? "http://10.0.2.2:4174"
  : "http://127.0.0.1:4174";
const { Channel, invoke } = window.__TAURI__.core;
const result = document.getElementById("result");

try {
  const update = await invoke("find_update");
  if (update) await invoke("install_update", { onProgress: new Channel() });
  result.textContent = update ? "installing" : "current";
} catch (error) {
  result.textContent = `failed: ${JSON.stringify(error)}`;
}
await fetch(`${UPDATE_SERVER}/report?result=${encodeURIComponent(result.textContent)}`, {
  mode: "no-cors",
});
