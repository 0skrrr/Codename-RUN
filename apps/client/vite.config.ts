import { fileURLToPath } from "node:url";
import { defineConfig } from "vite";

const DEV_SERVER_PORT = 5180;
const repositoryRoot = fileURLToPath(new URL("../..", import.meta.url));

export default defineConfig({
  clearScreen: false,
  server: { port: DEV_SERVER_PORT, strictPort: true, fs: { allow: [repositoryRoot] } },
});
