import { fileURLToPath } from "node:url";
import { defineConfig } from "vite";

const DEV_SERVER_PORT = 5180;
const repositoryRoot = fileURLToPath(new URL("../..", import.meta.url));

export default defineConfig({
  base: "./",
  clearScreen: false,
  build: { assetsInlineLimit: 0 },
  server: { port: DEV_SERVER_PORT, strictPort: true, fs: { allow: [repositoryRoot] } },
});
