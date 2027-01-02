import { readFileSync } from 'node:fs';

const csv = readFileSync('public/assets/releases.csv', 'utf8');
export const rows = csv.trim().split(/\r?\n/).slice(1).map((line) => {
  const [ref, sha, , , score, loc, declared] = line.split(',');
  return { ref, sha, score: Number(score), loc: Number(loc), declared: Number(declared) };
});
