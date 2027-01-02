import { defineConfig } from "@playwright/test";

// The page for an iPhone in a real browser, with the real server on this computer (tests/server.ts). Build it first:
//   npm run cloud:build && npx playwright test --config cloud/playwright.config.ts
export default defineConfig({
  testDir: "tests",
  testMatch: "*.e2e.ts",
  outputDir: "../test-results/cloud",
  forbidOnly: !!process.env.CI,
  reporter: process.env.CI ? [["github"], ["list"]] : "list",
  use: { trace: "off", screenshot: "only-on-failure", viewport: { width: 393, height: 852 }, isMobile: true, hasTouch: true },
});
