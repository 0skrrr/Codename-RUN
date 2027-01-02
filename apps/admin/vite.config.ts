import { fileURLToPath } from "node:url";
import { defineConfig } from "vite";

const DEV_SERVER_PORT = 5181;
const LOCAL_API = "http://127.0.0.1:3002";
const repositoryRoot = fileURLToPath(new URL("../..", import.meta.url));

export default defineConfig({
  base: "./",
  build: { assetsInlineLimit: 0 },
  server: {
    port: DEV_SERVER_PORT,
    strictPort: true,
    fs: { allow: [repositoryRoot] },
    proxy: { "/v1": LOCAL_API },
  },
});
