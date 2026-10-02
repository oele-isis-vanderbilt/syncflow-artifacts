#!/usr/bin/env node
/**
 * Design-system checker for web/src.
 *
 *   npm run check:design                 → scan all of web/src
 *   node scripts/check-design.mjs a.svelte → scan specific files
 *   (Claude Code PostToolUse hook)       → reads the edited file path from the
 *                                          hook JSON on stdin; files outside
 *                                          web/src (e.g. Rust) are ignored
 *
 * Exit 0 = clean. Exit 2 = violations (Claude Code shows stderr to Claude so it
 * fixes them in the same turn).
 *
 * Suppress a line with a preceding `<!-- design-ignore-next-line -->` or
 * `// design-ignore-next-line` comment, and say why.
 */
import { readFileSync, readdirSync, statSync, existsSync } from 'node:fs';
import { join, extname, relative, resolve, dirname, sep } from 'node:path';
import { fileURLToPath } from 'node:url';

const WEB_ROOT = resolve(dirname(fileURLToPath(import.meta.url)), '..');
const SRC_DIR = join(WEB_ROOT, 'src');
const SCAN_EXT = new Set(['.svelte', '.ts', '.js']);
const SKIP = [/\.d\.ts$/, /\.(test|spec)\.[jt]s$/];

// Tailwind palettes that are NOT design tokens. Status colors (red/green/yellow)
// are allowed only via Flowbite `color` props, so they're not listed as classes either.
const FOREIGN = [
	'slate',
	'zinc',
	'neutral',
	'stone',
	'red',
	'orange',
	'amber',
	'yellow',
	'lime',
	'green',
	'emerald',
	'teal',
	'cyan',
	'sky',
	'blue',
	'indigo',
	'violet',
	'purple',
	'fuchsia',
	'pink',
	'rose'
];
const UTIL =
	'(?:bg|text|border|ring|outline|fill|stroke|from|via|to|divide|placeholder|decoration|accent|caret|shadow)';

const RULES = [
	{
		id: 'raw-color',
		re: /#[0-9a-fA-F]{3,8}\b|\b(?:rgba?|hsla?|oklch)\(/g,
		msg: 'Raw color value. Use a token class (primary-*, secondary-*, gray-*).',
		exts: ['.svelte']
	},
	{
		id: 'arbitrary-value',
		re: /\b[a-z][a-z0-9-]*-\[[^\]\s]+\]/g,
		msg: 'Tailwind arbitrary value. Use the default scale, or ask to add a token.'
	},
	{
		id: 'foreign-palette',
		re: new RegExp(`(?:[a-z-]+:)*\\b${UTIL}-(?:${FOREIGN.join('|')})-\\d{2,3}\\b`, 'g'),
		msg: 'Non-token palette. Use primary-*/secondary-*/gray-*; status colors via Flowbite color props.'
	},
	{
		id: 'inline-style-color',
		re: /style=["'{][^"'}]*\b(?:color|background(?:-color)?)\s*:/g,
		msg: 'Inline color styling. Use token classes instead.',
		exts: ['.svelte']
	}
];

function walk(dir, out = []) {
	for (const name of readdirSync(dir)) {
		const p = join(dir, name);
		if (statSync(p).isDirectory()) walk(p, out);
		else if (SCAN_EXT.has(extname(p))) out.push(p);
	}
	return out;
}

function inScope(file) {
	return (
		file.startsWith(SRC_DIR + sep) && SCAN_EXT.has(extname(file)) && !SKIP.some((r) => r.test(file))
	);
}

function check(file) {
	const ext = extname(file);
	const lines = readFileSync(file, 'utf8').split('\n');
	const found = [];
	lines.forEach((line, i) => {
		if (i > 0 && lines[i - 1].includes('design-ignore-next-line')) return;
		for (const rule of RULES) {
			if (rule.exts && !rule.exts.includes(ext)) continue;
			for (const m of line.matchAll(rule.re)) {
				found.push(
					`${relative(process.cwd(), file)}:${i + 1}  [${rule.id}] "${m[0]}"  ${rule.msg}`
				);
			}
		}
	});
	return found;
}

async function hookFiles() {
	if (process.stdin.isTTY) return null;
	let raw = '';
	for await (const chunk of process.stdin) raw += chunk;
	if (!raw.trim()) return null;
	try {
		const input = JSON.parse(raw);
		const p = input?.tool_input?.file_path;
		if (!p) return [];
		return [resolve(input.cwd ?? process.cwd(), p)];
	} catch {
		return null;
	}
}

const args = process.argv.slice(2).map((f) => resolve(f));
const fromHook = args.length ? null : await hookFiles();
let files = args.length ? args : (fromHook ?? (existsSync(SRC_DIR) ? walk(SRC_DIR) : []));
files = files.filter((f) => existsSync(f) && inScope(f));

const violations = files.flatMap(check);
if (violations.length) {
	console.error(
		`Design system violations (${violations.length}). See web/docs/design-system.md:\n\n` +
			violations.join('\n')
	);
	process.exit(2);
}
if (!fromHook) console.log(`✓ Design check passed (${files.length} files)`);
