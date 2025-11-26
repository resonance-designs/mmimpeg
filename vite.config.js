// vite.config.js
import { defineConfig } from 'vite'
import vue from '@vitejs/plugin-vue'

export default defineConfig({
  plugins: [vue()],
  optimizeDeps: {
    // Don't try to pre-bundle Tauri API, it breaks Vite in WSL
    exclude: ['@tauri-apps/api']
  }
})
