/// <reference types="vitest/config" />
import { defineConfig } from 'vite'
import react from '@vitejs/plugin-react'

// https://vite.dev/config/
export default defineConfig({
  plugins: [react()],
  test: {
    // 阶段一只测纯逻辑，无需 DOM 环境
    environment: 'node',
    include: ['src/**/*.test.ts'],
  },
})
