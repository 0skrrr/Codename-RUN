import { createReadStream, statSync } from "node:fs";
import { createServer, type Server } from "node:http";

export const PORT = 4174;
const ANY_ADDRESS = "0.0.0.0";

export class UpdateServer {
  readonly #server: Server;
  readonly #requests: string[] = [];

  constructor(manifest: unknown, updateFile: string) {
    this.#server = createServer((request, response) => {
      const path = request.url ?? "/";
      console.log(`Request: ${path}`);
      this.#requests.push(path);
      if (path.endsWith("/latest.json")) {
        response.setHeader("Content-Type", "application/json").end(JSON.stringify(manifest));
      } else if (path.startsWith("/report")) {
        response.end();
      } else {
        response.setHeader("Content-Length", statSync(updateFile).size);
        createReadStream(updateFile).pipe(response);
      }
    }).listen(PORT, ANY_ADDRESS);
  }

  close(): void {
    this.#server.close();
    this.#server.closeAllConnections();
  }

  hasRequest(path: string): boolean {
    return this.#requests.includes(path);
  }

  forgetRequests(): void {
    this.#requests.length = 0;
  }
}
