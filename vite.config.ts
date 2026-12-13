import { defineConfig } from "vite";
export default defineConfig({
  server: { watch: { ignored: ["**/src-tauri/**"] } },
  build: {
    rollupOptions: {
      output: {
        manualChunks(id) {
          if (/node_modules\/(react|react-dom|scheduler)\//.test(id))
            return "ui";
        },
      },
    },
  },
});
