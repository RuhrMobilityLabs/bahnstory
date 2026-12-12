// Starts the backend for the E2E tests: fresh temporary database, the production build of
// the frontend, the lowest captcha difficulty and scaled rate limits (test only).
import { spawn } from "node:child_process";
import { mkdtempSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";

const here = dirname(fileURLToPath(import.meta.url));
const frontend = resolve(here, "..");
const backend = resolve(frontend, "../backend");
const dir = mkdtempSync(join(tmpdir(), "bahnstory-e2e-"));

function run(cmd, args, options) {
  return new Promise((ok, fail) => {
    const child = spawn(cmd, args, { stdio: "inherit", ...options });
    child.on("exit", (code) => (code === 0 ? ok() : fail(new Error(`${cmd} ${args.join(" ")} exited with ${code}`))));
  });
}

if (!process.env.E2E_SKIP_BUILD) {
  await run("npm", ["run", "build"], { cwd: frontend });
  await run("cargo", ["build", "--quiet"], { cwd: backend });
}

const server = spawn(join(backend, "target/debug/bahnstory"), [], {
  cwd: backend,
  stdio: "inherit",
  env: {
    ...process.env,
    BAHNSTORY_BIND: `127.0.0.1:${process.env.E2E_PORT ?? 8099}`,
    BAHNSTORY_DATABASE: join(dir, "e2e.db"),
    BAHNSTORY_STATIC_DIR: join(frontend, "dist"),
    BAHNSTORY_CAPTCHA_MAX_NUMBER: "1000",
    BAHNSTORY_RATE_LIMIT_SCALE: "1000",
    BAHNSTORY_ADMIN_TOKEN: "e2e-admin-token-0123456789-abcdefghijklmnop",
    BAHNSTORY_OPERATOR_NAME: "E2E",
    BAHNSTORY_OPERATOR_EMAIL: "e2e@example.org",
    BAHNSTORY_LOG: "warn",
  },
});

const stop = () => {
  server.kill("SIGTERM");
};
process.on("SIGTERM", stop);
process.on("SIGINT", stop);
server.on("exit", (code) => {
  rmSync(dir, { recursive: true, force: true });
  process.exit(code ?? 0);
});
