import assert from 'node:assert/strict';
import { createRequire } from 'node:module';

// Resolve the optimizer through Astro so the check exercises its actual dependency tree.
const site = createRequire(new URL('../site/package.json', import.meta.url));
const astro = createRequire(site.resolve('astro/package.json'));
const { optimize } = astro('svgo');

const svg = `<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 30 30">
  <style>.badge > path[type="ok"] { fill: #123456 }</style>
  <g class="badge">
    <path type="ok" d="M0 0h10v10z"/>
    <path type="other" d="M10 10h10v10z"/>
  </g>
</svg>`;
const { data } = optimize(svg, { plugins: ['inlineStyles'] });
assert.match(data, /<path[^>]*type="ok"[^>]*style="fill:#123456"/);
assert.doesNotMatch(data, /<path[^>]*type="other"[^>]*style=/);
assert.doesNotMatch(data, /<style>/);
