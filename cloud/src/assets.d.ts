/** A stylesheet of the app, with the pictures and fonts that it names in it. */
declare module "*.css?inline" {
  const css: string;
  export default css;
}

/** The files of the page for an iPhone, by their names after /phone/ (cloud/vite.config.ts). */
declare module "virtual:page" {
  /** Words as they are, and the bytes of anything else in base64. */
  export const files: Record<string, { type: string; text?: string; bytes?: string }>;
}
