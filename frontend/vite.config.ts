/// <reference types="vitest/config" />
import { defineConfig } from "vite";
import react from "@vitejs/plugin-react";
import { compression } from "vite-plugin-compression2";

// No external resources: everything (fonts, icons) is bundled. See docs/external-dependencies.md.
export default defineConfig({
  plugins: [react(), compression({ algorithms: ["gzip", "brotliCompress"], exclude: [/\.(woff2|png)$/] })],
  build: {
    // Never inline assets as data: URIs (keeps the CSP strict: font-src 'self').
    assetsInlineLimit: 0,
    target: "es2022",
    sourcemap: false,
  },
  worker: { format: "es" },
  server: {
    port: 5173,
    // API target; override with BAHNSTORY_API when :8080 is taken (e.g. by the Compose stack).
    proxy: { "/api": process.env.BAHNSTORY_API ?? "http://127.0.0.1:8080" },
  },
  test: {
    environment: "node",
    include: ["src/**/*.test.ts"],
  },
});
