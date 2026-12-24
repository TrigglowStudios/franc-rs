// Writes data/*.txt (the models of franc, in a form that is quick to read) and tests/cases.json (what franc answers).
// Run it after changing the versions in package.json: `npm install && npm run generate`.
import { mkdirSync, readdirSync, readFileSync, writeFileSync } from 'node:fs';

const root = new URL('..', import.meta.url);
const packages = { min: 'franc-min', common: 'franc', all: 'franc-all' };
const francs = {};

mkdirSync(new URL('data', root), { recursive: true });
for (const [size, name] of Object.entries(packages)) {
  const main = new URL(`node_modules/${name}/`, import.meta.url);
  francs[size] = await import(new URL('index.js', main).href);
  const { expressions } = await import(new URL('expressions.js', main).href);
  const { data } = await import(new URL('data.js', main).href);
  const lines = [];
  for (const [script, expression] of Object.entries(expressions)) {
    const whole = new RegExp(`^(?:${expression.source})$`);
    lines.push(`script ${script} ${ranges(whole)}`);
    for (const [language, model] of Object.entries(data[script] ?? {})) lines.push(`${language} ${model}`);
  }
  writeFileSync(new URL(`data/${size}.txt`, root), lines.join('\n') + '\n');
}

/** The code points an expression matches, as `first-last` in hexadecimal. */
function ranges(whole) {
  const found = [];
  let from = -1;
  for (let point = 0; point <= 0x110000; point++) {
    const surrogate = point >= 0xd800 && point <= 0xdfff;
    const matches = point < 0x110000 && !surrogate && whole.test(String.fromCodePoint(point));
    if (matches && from < 0) from = point;
    if (!matches && from >= 0) {
      found.push(from === point - 1 ? from.toString(16) : `${from.toString(16)}-${(point - 1).toString(16)}`);
      from = -1;
    }
  }
  return found.join(',');
}

// Always the same "random" cases.
let seed = 7;
const random = (max) => {
  seed = (Math.imul(seed, 1103515245) + 12345) & 0x7fffffff;
  return Math.floor((seed / 0x7fffffff) * max);
};

const declarations = new URL('node_modules/udhr/declaration/', import.meta.url);
const texts = readdirSync(declarations)
  .sort()
  .map((file) =>
    readFileSync(new URL(file, declarations), 'utf8')
      .replace(/<head>[^]*<\/head>/, ' ')
      .replace(/<[^>]*>/g, ' ')
      .replace(/\s+/g, ' ')
      .trim(),
  )
  .filter((text) => text.length > 400);
const slice = (text, length) => {
  const points = [...text];
  const from = random(Math.max(1, points.length - length));
  return points.slice(from, from + length).join('');
};

const cases = [];
const add = (text, options) => {
  const answers = {};
  for (const [size, { francAll }] of Object.entries(francs)) answers[size] = francAll(text, options).slice(0, 5);
  cases.push({ text, options, ...answers });
};
for (const text of texts) {
  add(slice(text, 120));
  add(slice(text, 10 + random(30)));
}
const [one, other] = [slice(texts[random(texts.length)], 60), slice(texts[random(texts.length)], 60)];
for (const text of [
  '', ' ', 'hi', 'too short', '0123456789', '12345 67890 !?', '😀😀😀😀😀😀😀', 'gg 😀 wp 😀 nice 😀', 'KEKW KEKW KEKW KEKW', 'aaaaaaaaaaaaaaaaaaaa',
  'İSTANBUL İÇİN GÜZEL BİR GÜN', 'ΟΔΟΣ ΑΝΘΡΩΠΟΣ ΚΑΛΗΜΕΡΑ', 'a\u0085b\ufeffc\u00a0d\u3000e f g h', 'ab\0cd\0ef\0gh\0ij', '日本語とEnglishの混ざった文章です', '한국어 and English 섞인 문장', `${one} ${other}`,
  '😀'.repeat(1030), `a${'😀'.repeat(1030)}`, 'the quick brown fox '.repeat(200), `${'x'.repeat(2040)} мир труд май`,
]) add(text);
const phrases = ['que tal estamos hoy en el directo', 'where are you going with that sword', 'привет всем кто смотрит стрим', '今日はとても楽しい配信でした', 'مرحبا بالجميع في هذا البث المباشر', '1234567890123'];
for (const text of phrases) {
  for (const options of [
    { only: ['spa', 'eng'] }, { only: ['por', 'rus', 'jpn'] }, { only: ['nope'] }, { ignore: ['spa', 'eng', 'rus', 'jpn', 'arb'] }, { only: ['spa', 'por'], ignore: ['spa'] }, { minLength: 3 }, { minLength: 40 },
  ]) add(text, options);
}
add('hey', { minLength: 3 });
add('', { minLength: 0 });
writeFileSync(new URL('tests/cases.json', root), `[\n${cases.map((c) => JSON.stringify(c)).join(',\n')}\n]\n`);
console.log(`${cases.length} cases`);
