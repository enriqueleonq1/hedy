// The documentation site: Starlight, English at the root and Spanish under /es/.
// The pages under reference/cli are generated from `hedy --help`
// (`HEDY_UPDATE_DOCS=1 cargo test -p hedy-cli docs_reference`).
import { defineConfig } from "astro/config";
import starlight from "@astrojs/starlight";
import starlightLlmsTxt from "starlight-llms-txt";

const repo = "https://github.com/enriqueleonq1/hedy";

export default defineConfig({
  site: "https://enriqueleonq1.github.io",
  base: "/hedy",
  integrations: [
    starlight({
      title: "Hedy",
      description: "Your coding AIs and your accounts, in one place.",
      logo: { src: "./src/assets/blob.svg", alt: "Blob" },
      favicon: "/favicon.svg",
      defaultLocale: "root",
      locales: {
        root: { label: "English", lang: "en" },
        es: { label: "Español", lang: "es" },
      },
      social: [{ icon: "github", label: "GitHub", href: repo }],
      components: { Hero: "./src/components/Hero.astro" },
      editLink: { baseUrl: `${repo}/edit/main/site/` },
      lastUpdated: true,
      customCss: [
        "@fontsource-variable/geist",
        "@fontsource-variable/geist-mono",
        "@fontsource-variable/sora",
        "./src/styles/hedy.css",
      ],
      plugins: [
        starlightLlmsTxt({
          projectName: "Hedy",
          description:
            "A desktop app and a `hedy` command to work with several coding AIs (Claude Code, Codex, Gemini CLI, Kimi Code, Antigravity, and DeepSeek, GLM, Kimi or Gemini by API key) and several accounts per provider. Everything runs locally.",
        }),
      ],
      sidebar: [
        {
          label: "Start here",
          translations: { es: "Empezar" },
          items: ["start/introduction", "start/quick-start", "start/installation"],
        },
        {
          label: "Guides",
          translations: { es: "Guías" },
          items: [
            "guides/accounts",
            "guides/tasks",
            "guides/terminal",
            "guides/memory",
            "guides/flows",
            "guides/sync-and-teams",
          ],
        },
        {
          label: "Concepts",
          translations: { es: "Conceptos" },
          items: ["concepts/principles", "concepts/how-it-works"],
        },
        {
          label: "Command reference",
          translations: { es: "Referencia de comandos" },
          collapsed: true,
          items: [{ autogenerate: { directory: "reference/cli" } }],
        },
        {
          label: "Changelog",
          translations: { es: "Novedades" },
          link: `${repo}/blob/main/CHANGELOG.md`,
          attrs: { target: "_blank" },
        },
      ],
    }),
  ],
});
