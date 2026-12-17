import { defineConfig } from 'astro/config';
import starlight from '@astrojs/starlight';

export default defineConfig({
  site: 'https://ariki.tools',
  trailingSlash: 'always',
  integrations: [
    starlight({
      title: 'Ariki',
      favicon: '/assets/logo.svg',
      disable404Route: true,
      logo: {
        src: './public/assets/logo.svg',
        alt: 'Ariki',
      },
      defaultLocale: 'root',
      locales: {
        root: { label: 'English', lang: 'en' },
        es: { label: 'Español', lang: 'es' },
      },
      social: [
        {
          icon: 'github',
          label: 'GitHub',
          href: 'https://github.com/ariki-tools/ariki',
        },
      ],
      editLink: {
        baseUrl: 'https://github.com/ariki-tools/ariki/edit/main/site/',
      },
      customCss: ['./src/styles/starlight.css'],
      head: [
        {
          tag: 'link',
          attrs: {
            rel: 'alternate',
            type: 'text/plain',
            href: '/llms.txt',
            title: 'Assistant guide',
          },
        },
        {
          tag: 'meta',
          attrs: {
            property: 'og:image',
            content: 'https://ariki.tools/assets/social-preview.png',
          },
        },
      ],
      sidebar: [
        {
          label: 'Getting started',
          translations: { es: 'Primeros pasos' },
          items: [
            {
              label: 'Overview',
              translations: { es: 'Resumen' },
              slug: 'docs',
            },
            {
              label: 'Quickstart',
              translations: { es: 'Inicio rápido' },
              slug: 'docs/getting-started/quickstart',
            },
            {
              label: 'Install & tools',
              translations: { es: 'Instalación y herramientas' },
              slug: 'docs/getting-started/install',
            },
            {
              label: 'Enable hooks',
              translations: { es: 'Activar hooks' },
              slug: 'docs/getting-started/enable-hooks',
            },
            {
              label: 'Agents',
              translations: { es: 'Agentes' },
              slug: 'docs/getting-started/agents',
            },
          ],
        },
        {
          label: 'Guides',
          translations: { es: 'Guías' },
          items: [
            {
              label: 'Feedback tiers',
              translations: { es: 'Niveles de revisión' },
              slug: 'docs/guides/tiers',
            },
            {
              label: 'Worktrees',
              translations: { es: 'Worktrees' },
              slug: 'docs/guides/worktrees',
            },
            {
              label: 'Local CI & tasks',
              translations: { es: 'CI local y tareas' },
              slug: 'docs/guides/local-ci',
            },
            {
              label: 'Risk-based review',
              translations: { es: 'Revisión por riesgo' },
              slug: 'docs/guides/review',
            },
            {
              label: 'Team policies',
              translations: { es: 'Políticas de equipo' },
              slug: 'docs/guides/policies',
            },
            {
              label: 'Keep docs in sync',
              translations: { es: 'Documentación al día' },
              slug: 'docs/guides/stale-docs',
            },
          ],
        },
        {
          label: 'Reference',
          translations: { es: 'Referencia' },
          items: [
            {
              label: 'CLI commands',
              translations: { es: 'Comandos CLI' },
              slug: 'docs/reference/commands',
            },
            {
              label: 'Configuration',
              translations: { es: 'Configuración' },
              slug: 'docs/reference/configuration',
            },
            {
              label: 'Guard rules',
              translations: { es: 'Reglas de guard' },
              slug: 'docs/reference/guard-rules',
            },
            {
              label: 'Status line',
              translations: { es: 'Status line' },
              slug: 'docs/reference/statusline',
            },
            {
              label: 'Data & privacy',
              translations: { es: 'Datos y privacidad' },
              slug: 'docs/reference/data-and-privacy',
            },
          ],
        },
        {
          label: 'Troubleshooting',
          translations: { es: 'Solución de problemas' },
          slug: 'docs/troubleshooting',
        },
        {
          label: 'Changelog',
          translations: { es: 'Historial de cambios' },
          slug: 'docs/changelog',
        },
      ],
    }),
  ],
});
