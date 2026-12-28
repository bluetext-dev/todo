import react from "@vitejs/plugin-react";
import { defineConfig } from "vite";
import { proxy } from "./bluetext.proxy.js";

export default defineConfig({
  root: "src",
  plugins: [react()],
  build: { outDir: "../dist", emptyOutDir: true },
  server: {
    host: "0.0.0.0",
    port: Number(process.env.PORT),
    strictPort: true,
    // Written by `b deploy`: which paths the dev server forwards into the cluster.
    proxy,
  },
});
