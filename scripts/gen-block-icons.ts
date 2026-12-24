//! Generates the vector voxel block icon set under `assets/icons/blocks/`.
//!
//! Usage: `bun run gen:blocks`
//!
//! Design rules:
//! - Isometric voxel silhouette (one icon grid), smooth vector shapes, no pixel mosaics.
//! - Every icon is a standalone 512x512 SVG with a transparent background.
//! - Details live in each face's local 2D space and are mapped by an affine matrix, so
//!   grids, lettering, tools and crystals sit exactly on the isometric plane.

import { mkdirSync, writeFileSync } from "node:fs";
import { join } from "node:path";

const ROOT = join(import.meta.dir, "..");
const OUT_DIR = join(ROOT, "assets", "icons", "blocks");

// ---------------------------------------------------------------------------
// Geometry
// ---------------------------------------------------------------------------

const S = Math.hypot(188, 106); // isometric edge length (~215.82)
const KX = 188 / S; // 0.871...
const KY = 106 / S; // 0.491...
const N = (v: number): string => String(Math.round(v * 100) / 100);

interface Pt {
  x: number;
  y: number;
}

interface Geom {
  topY: number;
  sideH: number;
  T: Pt;
  UR: Pt;
  C: Pt;
  UL: Pt;
  LL: Pt;
  B: Pt;
  LR: Pt;
}

function geometry(topY = 46, sideH = 204): Geom {
  return {
    topY,
    sideH,
    T: { x: 256, y: topY },
    UR: { x: 444, y: topY + 106 },
    C: { x: 256, y: topY + 212 },
    UL: { x: 68, y: topY + 106 },
    LL: { x: 68, y: topY + 106 + sideH },
    B: { x: 256, y: topY + 212 + sideH },
    LR: { x: 444, y: topY + 106 + sideH },
  };
}

const G = geometry();

const gTop = (g: Geom, x: number, y: number): Pt => ({
  x: 256 + KX * (x - y),
  y: g.T.y + KY * (x + y),
});
const gLeft = (g: Geom, x: number, y: number): Pt => ({
  x: 68 + KX * x,
  y: g.UL.y + KY * x + y,
});
const gRight = (g: Geom, x: number, y: number): Pt => ({
  x: 444 - KX * x,
  y: g.UR.y + KY * x + y,
});

// ---------------------------------------------------------------------------
// Small helpers
// ---------------------------------------------------------------------------

function stops(colors: string[]): string {
  const step = 1 / (colors.length - 1);
  return colors
    .map((c, i) => `<stop offset="${(i * step).toFixed(3)}" stop-color="${c}"/>`)
    .join("");
}

function smoothPath(points: [number, number][], tension = 1): string {
  // Catmull-Rom spline converted to cubic Beziers.
  if (points.length < 2) return "";
  const p = points;
  let d = `M ${N(p[0][0])} ${N(p[0][1])}`;
  for (let i = 0; i < p.length - 1; i++) {
    const p0 = p[i - 1] ?? p[i];
    const p1 = p[i];
    const p2 = p[i + 1];
    const p3 = p[i + 2] ?? p2;
    const c1x = p1[0] + ((p2[0] - p0[0]) / 6) * tension;
    const c1y = p1[1] + ((p2[1] - p0[1]) / 6) * tension;
    const c2x = p2[0] - ((p3[0] - p1[0]) / 6) * tension;
    const c2y = p2[1] - ((p3[1] - p1[1]) / 6) * tension;
    d += ` C ${N(c1x)} ${N(c1y)} ${N(c2x)} ${N(c2y)} ${N(p2[0])} ${N(p2[1])}`;
  }
  return d;
}

function star4(x: number, y: number, s: number, color = "#ffffff", opacity = 1): string {
  const k = s * 0.16;
  return `<path d="M ${N(x)} ${N(y - s)} Q ${N(x + k)} ${N(y - k)} ${N(x + s)} ${N(y)} Q ${N(x + k)} ${N(y + k)} ${N(x)} ${N(y + s)} Q ${N(x - k)} ${N(y + k)} ${N(x - s)} ${N(y)} Q ${N(x - k)} ${N(y - k)} ${N(x)} ${N(y - s)} Z" fill="${color}" opacity="${opacity}"/>`;
}

function starburst(x: number, y: number, long: number, short: number, points: number, rotate = 0): string {
  const pts: string[] = [];
  for (let i = 0; i < points * 2; i++) {
    const r = i % 2 === 0 ? long : short;
    const a = (Math.PI * i) / points + (rotate * Math.PI) / 180 - Math.PI / 2;
    pts.push(`${N(x + Math.cos(a) * r)} ${N(y + Math.sin(a) * r)}`);
  }
  return pts.join(" L ");
}

function gem(cx: number, cy: number, r: number, rot = 0): string {
  const R = r;
  return `<g transform="translate(${N(cx)} ${N(cy)}) rotate(${rot})">
        <circle r="${N(R * 1.7)}" fill="url(#gemGlow)"/>
        <path d="M 0 ${N(-1.24 * R)} L ${N(1.06 * R)} ${N(-0.34 * R)} L ${N(0.9 * R)} ${N(0.76 * R)} L 0 ${N(1.24 * R)} L ${N(-0.88 * R)} ${N(0.78 * R)} L ${N(-1.08 * R)} ${N(-0.3 * R)} Z" fill="#1a2b42" opacity=".62"/>
        <path d="M 0 ${N(-R)} L ${N(0.86 * R)} ${N(-0.28 * R)} L ${N(0.74 * R)} ${N(0.62 * R)} L 0 ${N(1.02 * R)} L ${N(-0.72 * R)} ${N(0.64 * R)} L ${N(-0.86 * R)} ${N(-0.28 * R)} Z" fill="url(#gemGrad)" stroke="#e2fdff" stroke-opacity=".7" stroke-width="${N(R * 0.075)}" stroke-linejoin="round"/>
        <path d="M 0 ${N(-R)} L ${N(-0.86 * R)} ${N(-0.28 * R)} L ${N(-0.12 * R)} ${N(-0.04 * R)} Z" fill="#ffffff" opacity=".48"/>
        <path d="M 0 ${N(-R)} L ${N(0.86 * R)} ${N(-0.28 * R)} L ${N(0.12 * R)} ${N(-0.04 * R)} Z" fill="#ffffff" opacity=".2"/>
        <path d="M ${N(-0.86 * R)} ${N(-0.28 * R)} L ${N(-0.72 * R)} ${N(0.64 * R)} L ${N(-0.12 * R)} ${N(-0.04 * R)} Z" fill="#0b6a8f" opacity=".4"/>
        <path d="M ${N(0.86 * R)} ${N(-0.28 * R)} L ${N(0.74 * R)} ${N(0.62 * R)} L ${N(0.12 * R)} ${N(-0.04 * R)} Z" fill="#095775" opacity=".42"/>
        <path d="M ${N(-0.12 * R)} ${N(-0.04 * R)} L ${N(0.12 * R)} ${N(-0.04 * R)} L ${N(0.74 * R)} ${N(0.62 * R)} L 0 ${N(1.02 * R)} L ${N(-0.72 * R)} ${N(0.64 * R)} Z" fill="#0f7fa6" opacity=".22"/>
        <path d="M ${N(-0.36 * R)} ${N(-0.5 * R)} L ${N(-0.1 * R)} ${N(-0.72 * R)}" fill="none" stroke="#ffffff" stroke-opacity=".85" stroke-width="${N(R * 0.095)}" stroke-linecap="round"/>
        <circle cx="${N(R * 0.34)}" cy="${N(-0.34 * R)}" r="${N(R * 0.075)}" fill="#ffffff" opacity=".8"/>
      </g>`;
}

function pebble(cx: number, cy: number, rx: number, ry: number, rot: number, light: string, dark: string): string {
  return `<g transform="translate(${N(cx)} ${N(cy)}) rotate(${rot})">
        <ellipse rx="${N(rx)}" ry="${N(ry)}" fill="${dark}" opacity=".62"/>
        <ellipse cx="${N(-rx * 0.13)}" cy="${N(-ry * 0.22)}" rx="${N(rx * 0.82)}" ry="${N(ry * 0.7)}" fill="${light}"/>
        <ellipse cx="${N(-rx * 0.34)}" cy="${N(-ry * 0.44)}" rx="${N(rx * 0.3)}" ry="${N(ry * 0.18)}" fill="#ffffff" opacity=".25"/>
      </g>`;
}

// ---------------------------------------------------------------------------
// Cube builder
// ---------------------------------------------------------------------------

/** Strips the outer <svg> wrapper and scopes every id so an icon can be inlined safely. */
function inlineSvg(svg: string, prefix: string): string {
  return svg
    .replace(/^<svg[^>]*>/, "")
    .replace(/<\/svg>\s*$/, "")
    .replace(/<title[\s\S]*?<\/title>/, "")
    .replace(/<desc[\s\S]*?<\/desc>/, "")
    .replace(/\bid="([^"]+)"/g, (_m, id: string) => `id="${prefix}-${id}"`)
    .replace(/url\(#([^)]+)\)/g, (_m, id: string) => `url(#${prefix}-${id})`)
    .replace(/href="#([^"]+)"/g, (_m, id: string) => `href="#${prefix}-${id}"`);
}

interface CubeOptions {
  slug: string;
  title: string;
  desc: string;
  geom?: Geom;
  palette: {
    top: string[];
    left: string[];
    right: string[];
    outline: string;
  };
  extraDefs?: string;
  top: string;
  left: string;
  right: string;
  /** Drawn after the three faces, before the outer outline. */
  global?: string;
  /** Drawn after the outer outline (sparkles, embers...). */
  afterOutline?: string;
  topRim?: boolean;
  shadow?: { cy?: number; rx?: number; ry?: number; opacity?: number };
  outlineWidth?: number;
  /** Skip the common bottom ambient-occlusion strip on the side faces. */
  noBottomAo?: boolean;
  noTopBase?: boolean;
}

function renderCube(o: CubeOptions): string {
  const g = o.geom ?? G;
  const H = g.sideH;
  const topM = `matrix(${N(KX)} ${N(KY)} ${N(-KX)} ${N(KY)} 256 ${g.T.y})`;
  const leftM = `matrix(${N(KX)} ${N(KY)} 0 1 68 ${g.UL.y})`;
  const rightM = `matrix(${N(-KX)} ${N(KY)} 0 1 444 ${g.UR.y})`;

  const sh = { rx: 186, ry: 30, opacity: 0.42, cy: g.B.y + 3, ...(o.shadow ?? {}) };
  const outline = `M ${g.T.x} ${g.T.y} L ${g.UR.x} ${g.UR.y} L ${g.LR.x} ${g.LR.y} L ${g.B.x} ${g.B.y} L ${g.LL.x} ${g.LL.y} L ${g.UL.x} ${g.UL.y} Z`;
  const rim =
    o.topRim === false
      ? ""
      : `<path d="M 8 8 H ${N(S - 8)}" fill="none" stroke="#ffffff" stroke-opacity=".3" stroke-width="2.6" stroke-linecap="round"/>
      <path d="M 8 8 V ${N(S - 8)}" fill="none" stroke="#ffffff" stroke-opacity=".3" stroke-width="2.6" stroke-linecap="round"/>`;
  const ao = o.noBottomAo
    ? ""
    : `<rect x="0" y="${N(H - 44)}" width="${N(S)}" height="44" fill="url(#aoBottom)"/>`;

  return `<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 512 512" width="512" height="512" fill="none" role="img" aria-labelledby="title desc">
  <!-- Generated by scripts/gen-block-icons.ts; do not edit by hand. -->
  <title id="title">${o.title}</title>
  <desc id="desc">${o.desc}</desc>
  <defs>
    <radialGradient id="groundShadow" cx="50%" cy="50%" r="50%">
      <stop offset="0" stop-color="#05070c" stop-opacity="${sh.opacity}"/>
      <stop offset=".55" stop-color="#05070c" stop-opacity="${N(sh.opacity * 0.42)}"/>
      <stop offset="1" stop-color="#05070c" stop-opacity="0"/>
    </radialGradient>
    <linearGradient id="topGrad" x1="0" y1="0" x2="1" y2="1">${stops(o.palette.top)}</linearGradient>
    <linearGradient id="leftGrad" x1="0" y1="0" x2=".85" y2="1">${stops(o.palette.left)}</linearGradient>
    <linearGradient id="rightGrad" x1="0" y1="0" x2=".85" y2="1">${stops(o.palette.right)}</linearGradient>
    <linearGradient id="aoBottom" x1="0" y1="0" x2="0" y2="1">
      <stop offset="0" stop-color="#000000" stop-opacity="0"/>
      <stop offset="1" stop-color="#000000" stop-opacity=".16"/>
    </linearGradient>
    <clipPath id="clipTop"><rect width="${N(S)}" height="${N(S)}"/></clipPath>
    <clipPath id="clipLeft"><rect width="${N(S)}" height="${N(H)}"/></clipPath>
    <clipPath id="clipRight"><rect width="${N(S)}" height="${N(H)}"/></clipPath>
${o.extraDefs ?? ""}
  </defs>
  <ellipse cx="256" cy="${N(sh.cy)}" rx="${N(sh.rx)}" ry="${N(sh.ry)}" fill="url(#groundShadow)"/>
  <g id="${o.slug}">
    <g transform="${topM}">
      <g clip-path="url(#clipTop)">
        ${o.noTopBase ? "" : `<rect width="${N(S)}" height="${N(S)}" fill="url(#topGrad)"/>`}
${o.top}
${rim}
      </g>
    </g>
    <g transform="${leftM}">
      <g clip-path="url(#clipLeft)">
        <rect width="${N(S)}" height="${N(H)}" fill="url(#leftGrad)"/>
${o.left}
${ao}
      </g>
    </g>
    <g transform="${rightM}">
      <g clip-path="url(#clipRight)">
        <rect width="${N(S)}" height="${N(H)}" fill="url(#rightGrad)"/>
${o.right}
${ao}
      </g>
    </g>
${o.global ?? ""}
    <path d="${outline}" fill="none" stroke="${o.palette.outline}" stroke-width="${o.outlineWidth ?? 3.4}" stroke-linejoin="round"/>
${o.afterOutline ?? ""}
  </g>
</svg>
`;
}

// ---------------------------------------------------------------------------
// 1. Grass Block
// ---------------------------------------------------------------------------

function grassBlock(): string {
  const patchPts: [number, number][] = [
    [0, 24],
    [12, 30],
    [25, 32],
    [38, 27],
    [50, 34],
    [62, 46],
    [77, 49],
    [92, 40],
    [106, 34],
    [119, 43],
    [132, 50],
    [146, 44],
    [158, 32],
    [172, 28],
    [186, 34],
    [200, 30],
    [S, 22],
  ];
  const fringeL = smoothPath([...patchPts].reverse());
  const rightPts: [number, number][] = [
    [0, 24],
    [12, 28],
    [26, 36],
    [40, 32],
    [54, 28],
    [68, 34],
    [82, 46],
    [97, 49],
    [112, 42],
    [126, 34],
    [140, 30],
    [153, 38],
    [166, 48],
    [180, 44],
    [194, 32],
    [206, 28],
    [S, 22],
  ];
  const fringeR = smoothPath([...rightPts].reverse());

  const extraDefs = `    <linearGradient id="fringeL" x1="0" y1="0" x2="0" y2="1">
      <stop offset="0" stop-color="#83da72"/><stop offset="1" stop-color="#3f9a53"/>
    </linearGradient>
    <linearGradient id="fringeR" x1="0" y1="0" x2="0" y2="1">
      <stop offset="0" stop-color="#5dbb64"/><stop offset="1" stop-color="#2f7d45"/>
    </linearGradient>
    <linearGradient id="dirtAo" x1="0" y1="0" x2="0" y2="1">
      <stop offset="0" stop-color="#3a2012" stop-opacity=".34"/><stop offset="1" stop-color="#3a2012" stop-opacity="0"/>
    </linearGradient>
    <linearGradient id="bladeA" x1="0" y1="1" x2="1" y2="0">
      <stop offset="0" stop-color="#3f9d52"/><stop offset="1" stop-color="#9beb7f"/>
    </linearGradient>
    <linearGradient id="bladeB" x1="0" y1="1" x2="0" y2="0">
      <stop offset="0" stop-color="#49ad59"/><stop offset="1" stop-color="#b4f28f"/>
    </linearGradient>`;

  const dirtL = `
        <path d="M 0 0 H ${N(S)} V 70 H 0 Z" fill="url(#dirtAo)"/>
        <path d="M 14 92 C 38 84 62 96 86 88" fill="none" stroke="#6f452b" stroke-opacity=".26" stroke-width="3" stroke-linecap="round"/>
        <path d="M 122 168 C 142 158 164 168 186 158" fill="none" stroke="#6f452b" stroke-opacity=".22" stroke-width="2.6" stroke-linecap="round"/>
        ${pebble(56, 118, 17, 10, -12, "#c9976f", "#6f4429")}
        ${pebble(164, 154, 21, 12, 13, "#b78561", "#5f3a23")}
        ${pebble(116, 182, 10, 6, 6, "#c89771", "#6f4429")}
        ${pebble(26, 166, 7, 4.5, -6, "#b78561", "#5f3a23")}
        <circle cx="98" cy="140" r="3.4" fill="#d8ad88" opacity=".55"/>
        <circle cx="190" cy="118" r="3.8" fill="#694128" opacity=".45"/>
        <circle cx="30" cy="94" r="3.2" fill="#694128" opacity=".4"/>
        <path d="M 0 0 H ${N(S)} V 22 H 0 Z" fill="url(#fringeL)"/>
        <path d="M ${N(S)} 22 ${fringeL.slice(fringeL.indexOf("C") - 1)} Z" fill="url(#fringeL)"/>
        <path d="M 14 15 C 52 12 92 20 130 15 C 158 12 186 16 ${N(S)} 14" fill="none" stroke="#d9ffc2" stroke-opacity=".3" stroke-width="3" stroke-linecap="round"/>
        <path d="${fringeL.replace("M", "M ")}" fill="none" stroke="#2a7a40" stroke-opacity=".35" stroke-width="2.2" stroke-linejoin="round" transform="translate(0 3)"/>`;

  const dirtR = `
        <path d="M 0 0 H ${N(S)} V 70 H 0 Z" fill="url(#dirtAo)"/>
        <path d="M 16 104 C 42 96 64 108 92 100" fill="none" stroke="#4d2c1b" stroke-opacity=".28" stroke-width="3" stroke-linecap="round"/>
        <path d="M 120 150 C 144 142 166 154 190 146" fill="none" stroke="#4d2c1b" stroke-opacity=".24" stroke-width="2.6" stroke-linecap="round"/>
        ${pebble(76, 132, 18, 11, -8, "#a57654", "#4b2d1c")}
        ${pebble(158, 174, 14, 8, 9, "#96694a", "#452818")}
        ${pebble(116, 108, 9, 5.5, -15, "#a57654", "#4b2d1c")}
        ${pebble(194, 124, 7, 4.5, 5, "#96694a", "#452818")}
        <circle cx="44" cy="164" r="3.6" fill="#4a2c1b" opacity=".45"/>
        <circle cx="136" cy="88" r="3" fill="#b18765" opacity=".5"/>
        <circle cx="24" cy="88" r="3.4" fill="#4a2c1b" opacity=".4"/>
        <path d="M 0 0 H ${N(S)} V 22 H 0 Z" fill="url(#fringeR)"/>
        <path d="M ${N(S)} 22 ${fringeR.slice(fringeR.indexOf("C") - 1)} Z" fill="url(#fringeR)"/>
        <path d="M 14 14 C 50 18 90 11 128 15 C 160 18 188 12 ${N(S)} 14" fill="none" stroke="#bff2b0" stroke-opacity=".22" stroke-width="3" stroke-linecap="round"/>
        <path d="${fringeR.replace("M", "M ")}" fill="none" stroke="#1e5e32" stroke-opacity=".4" stroke-width="2.2" stroke-linejoin="round" transform="translate(0 3)"/>`;

  const tuftA = gTop(G, 70, 136);
  const tuftB = gTop(G, 150, 80);

  const top = `
        <path d="M 26 96 C 36 70 68 60 92 72 C 110 80 112 104 96 120 C 76 138 40 134 28 116 C 22 108 22 102 26 96 Z" fill="#e9ffc4" opacity=".22"/>
        <path d="M 118 44 C 138 34 164 42 172 62 C 178 78 164 94 144 94 C 124 94 110 78 110 62 C 110 54 112 48 118 44 Z" fill="#2f974d" opacity=".16"/>
        <path d="M 128 160 C 142 150 168 152 184 168 C 196 180 190 200 172 206 C 152 212 130 202 124 184 C 122 174 122 166 128 160 Z" fill="#e9ffc4" opacity=".16"/>
        <path d="M 54 172 C 68 160 90 164 100 178 C 106 188 96 200 80 202 C 64 204 50 190 54 172 Z" fill="#2f974d" opacity=".14"/>
        <path d="M 42 142 C 44 126 58 116 76 116 C 70 128 62 140 52 148 Z" fill="#e4ffc0" opacity=".3"/>
        <path d="M 146 108 C 158 98 178 100 190 112 C 178 122 162 124 146 116 Z" fill="#d9ffb6" opacity=".22"/>`;

  const global = `
    <g transform="translate(${N(tuftA.x)} ${N(tuftA.y)})">
      <ellipse cx="2" cy="2" rx="16" ry="5.5" fill="#2c8445" opacity=".4"/>
      <path d="M -6 2 C -8 -12 -16 -24 -27 -32 C -14 -29 -2 -18 0 0 Z" fill="#4cb35b"/>
      <path d="M 10 3 C 16 -10 26 -18 38 -20 C 29 -10 23 0 17 6 Z" fill="#3f9f52"/>
      <path d="M 1 3 C -2 -16 4 -34 15 -45 C 14 -30 12 -12 8 3 Z" fill="url(#bladeB)"/>
      <path d="M 5 -8 C 5 -20 8 -31 13 -39" fill="none" stroke="#e2ffc4" stroke-opacity=".5" stroke-width="2" stroke-linecap="round"/>
    </g>
    <g transform="translate(${N(tuftB.x)} ${N(tuftB.y)}) scale(.82)">
      <ellipse cx="1" cy="2" rx="15" ry="5" fill="#2c8445" opacity=".38"/>
      <path d="M -7 2 C -10 -12 -18 -22 -28 -28 C -15 -26 -3 -17 -1 0 Z" fill="url(#bladeA)"/>
      <path d="M 2 3 C 0 -15 7 -31 19 -41 C 16 -27 13 -11 9 3 Z" fill="#7bd86e"/>
      <path d="M 9 3 C 16 -8 25 -14 36 -15 C 28 -7 21 1 15 6 Z" fill="#43a557"/>
      <path d="M 4 -8 C 5 -19 9 -29 15 -36" fill="none" stroke="#e7ffcb" stroke-opacity=".5" stroke-width="2" stroke-linecap="round"/>
    </g>`;

  return renderCube({
    slug: "grass-block",
    title: "Grass Block",
    desc: "Vector voxel Minecraft grass block with curved grass fringe, pebbles and grass tufts.",
    palette: {
      top: ["#b9f58b", "#86dc6d", "#55bc5e"],
      left: ["#b57e55", "#8d5a3b"],
      right: ["#81543a", "#5f3c29"],
      outline: "#1f301f",
    },
    extraDefs,
    top,
    left: dirtL,
    right: dirtR,
    global,
  });
}

// ---------------------------------------------------------------------------
// 2. Diamond Ore
// ---------------------------------------------------------------------------

function diamondOre(): string {
  const extraDefs = `    <radialGradient id="gemGlow" cx="50%" cy="50%" r="50%">
      <stop offset="0" stop-color="#6feaff" stop-opacity=".4"/>
      <stop offset=".55" stop-color="#43c9ee" stop-opacity=".14"/>
      <stop offset="1" stop-color="#43c9ee" stop-opacity="0"/>
    </radialGradient>
    <linearGradient id="gemGrad" x1="0" y1="0" x2=".7" y2="1">
      <stop offset="0" stop-color="#a9f8ff"/><stop offset=".45" stop-color="#45d4ed"/><stop offset="1" stop-color="#1688b2"/>
    </linearGradient>`;

  const top = `
        <path d="M 20 62 C 30 40 58 32 80 42 C 94 48 98 64 84 76 C 68 90 42 94 26 82 C 18 76 16 70 20 62 Z" fill="#f2f6fa" opacity=".3"/>
        <path d="M 124 154 C 140 138 170 136 188 150 C 204 164 198 186 178 194 C 158 202 136 194 126 178 C 122 170 122 160 124 154 Z" fill="#58667d" opacity=".26"/>
        <path d="M 144 28 C 164 30 182 42 190 58 C 176 50 158 44 140 44 Z" fill="#eef3f8" opacity=".22"/>
        <path d="M 94 28 C 100 40 96 50 108 60 C 116 68 112 78 118 84" fill="none" stroke="#4e5c72" stroke-opacity=".38" stroke-width="2.2" stroke-linecap="round"/>
        <path d="M 182 106 C 170 114 164 124 166 134" fill="none" stroke="#4e5c72" stroke-opacity=".36" stroke-width="2.2" stroke-linecap="round"/>
        <path d="M 22 146 C 34 154 42 166 40 184" fill="none" stroke="#4e5c72" stroke-opacity=".34" stroke-width="2.2" stroke-linecap="round"/>
        <path d="M 72 162 C 84 158 94 162 102 170" fill="none" stroke="#4e5c72" stroke-opacity=".28" stroke-width="2" stroke-linecap="round"/>
        ${gem(58, 78, 14, -12)}
        ${gem(122, 112, 21, 6)}
        ${gem(164, 156, 14, 18)}
        <path d="M 86 46 l 5 9 l 9 4 l -9 4 l -5 9 l -4 -9 l -9 -4 l 9 -4 z" fill="#7cecf8" opacity=".8"/>
        <path d="M 188 88 l 3.5 6.5 l 6.5 3.5 l -6.5 3.5 l -3.5 6.5 l -3.5 -6.5 l -6.5 -3.5 l 6.5 -3.5 z" fill="#7cecf8" opacity=".68"/>`;

  const left = `
        <path d="M 10 46 C 38 62 70 56 96 44 C 116 34 138 40 160 50 C 140 62 112 64 88 68 C 58 74 30 68 10 58 Z" fill="#dfe8f2" opacity=".2"/>
        <path d="M 116 176 C 138 162 168 170 198 160 C 206 168 196 188 172 194 C 148 200 128 192 116 176 Z" fill="#3e4b61" opacity=".24"/>
        <path d="M 14 138 C 32 146 48 158 62 176" fill="none" stroke="#3f4c62" stroke-opacity=".36" stroke-width="2.2" stroke-linecap="round"/>
        <path d="M 104 58 C 122 66 136 78 146 94" fill="none" stroke="#3f4c62" stroke-opacity=".32" stroke-width="2.2" stroke-linecap="round"/>
        <path d="M 178 174 C 188 178 198 184 206 194" fill="none" stroke="#3f4c62" stroke-opacity=".3" stroke-width="2" stroke-linecap="round"/>
        ${gem(54, 86, 23, -8)}
        ${gem(166, 62, 12, 14)}
        ${gem(148, 150, 17, 10)}
        <path d="M 100 112 l 4 7 l 7 4 l -7 4 l -4 7 l -4 -7 l -7 -4 l 7 -4 z" fill="#7cecf8" opacity=".82"/>
        <path d="M 30 168 l 3.5 6 l 6 3.5 l -6 3.5 l -3.5 6 l -3.5 -6 l -6 -3.5 l 6 -3.5 z" fill="#7cecf8" opacity=".62"/>
        <path d="M 122 34 l 3 5.5 l 5.5 3 l -5.5 3 l -3 5.5 l -3 -5.5 l -5.5 -3 l 5.5 -3 z" fill="#7cecf8" opacity=".6"/>`;

  const right = `
        <path d="M 8 52 C 32 62 60 58 86 48 C 106 40 130 44 150 54 C 128 68 102 70 78 72 C 50 76 26 70 8 62 Z" fill="#c9d5e4" opacity=".14"/>
        <path d="M 118 170 C 142 160 172 168 200 158 C 206 170 190 188 164 192 C 142 194 126 186 118 170 Z" fill="#2d384b" opacity=".28"/>
        <path d="M 112 34 C 126 44 136 56 142 70" fill="none" stroke="#2c374a" stroke-opacity=".4" stroke-width="2.2" stroke-linecap="round"/>
        <path d="M 18 132 C 36 140 50 154 58 172" fill="none" stroke="#2c374a" stroke-opacity=".4" stroke-width="2.2" stroke-linecap="round"/>
        <path d="M 174 182 C 186 184 196 190 204 198" fill="none" stroke="#2c374a" stroke-opacity=".34" stroke-width="2" stroke-linecap="round"/>
        ${gem(62, 82, 19, 8)}
        ${gem(152, 124, 22, -6)}
        ${gem(68, 166, 12, 16)}
        <path d="M 186 62 l 4 7 l 7 4 l -7 4 l -4 7 l -4 -7 l -7 -4 l 7 -4 z" fill="#7cecf8" opacity=".76"/>
        <path d="M 118 172 l 3 5.5 l 5.5 3 l -5.5 3 l -3 5.5 l -3 -5.5 l -5.5 -3 l 5.5 -3 z" fill="#7cecf8" opacity=".62"/>
        <path d="M 190 148 l 3 5.5 l 5.5 3 l -5.5 3 l -3 5.5 l -3 -5.5 l -5.5 -3 l 5.5 -3 z" fill="#7cecf8" opacity=".6"/>`;

  const pTop = gTop(G, 122, 112);
  const pLeft = gLeft(G, 54, 86);
  const pRight = gRight(G, 152, 124);

  const afterOutline = `
    <g>
      ${star4(pTop.x + 62, pTop.y - 44, 15, "#effeff", 0.95)}
      ${star4(pTop.x + 78, pTop.y - 16, 6.5, "#c8f8ff", 0.85)}
      ${star4(pLeft.x - 22, pLeft.y - 30, 11, "#effeff", 0.9)}
      ${star4(pRight.x + 30, pRight.y - 22, 12.5, "#effeff", 0.9)}
      ${star4(pRight.x + 46, pRight.y + 4, 6, "#c8f8ff", 0.8)}
      <circle cx="${N(pTop.x - 54)}" cy="${N(pTop.y - 44)}" r="3.2" fill="#a9f6ff" opacity=".85"/>
      <circle cx="${N(pLeft.x - 44)}" cy="${N(pLeft.y + 58)}" r="2.8" fill="#a9f6ff" opacity=".75"/>
    </g>`;

  return renderCube({
    slug: "diamond-ore",
    title: "Diamond Ore",
    desc: "Vector voxel Minecraft diamond ore block with faceted cyan crystals on stone.",
    palette: {
      top: ["#c9d3e0", "#aab6c6", "#8b99ad"],
      left: ["#8a97ad", "#748199", "#626e85"],
      right: ["#636e86", "#515c72", "#434c60"],
      outline: "#1c2433",
    },
    extraDefs,
    top,
    left,
    right,
    afterOutline,
  });
}

// ---------------------------------------------------------------------------
// 3. TNT
// ---------------------------------------------------------------------------

function tntWord(fill: string): string {
  const y = 80;
  const T = (x: number) => `M ${x} ${y} h 36 v 10 h -13 v 34 h -10 v -34 h -13 z`;
  const Nn = (x: number) =>
    `M ${x} ${y} h 10 l 18 26 V ${y} h 10 v 44 h -10 l -18 -26 v 26 h -10 z`;
  const x0 = (S - 132) / 2;
  return `<path d="${T(x0)} ${Nn(x0 + 47)} ${T(x0 + 96)}" fill="${fill}" stroke="${fill}" stroke-width="2" stroke-linejoin="round"/>`;
}

function tnt(): string {
  const extraDefs = `    <linearGradient id="bandL" x1="0" y1="0" x2="0" y2="1">
      <stop offset="0" stop-color="#fdf6ea"/><stop offset=".22" stop-color="#fffaf1"/><stop offset=".8" stop-color="#efe2d0"/><stop offset="1" stop-color="#d9c7b2"/>
    </linearGradient>
    <linearGradient id="bandR" x1="0" y1="0" x2="0" y2="1">
      <stop offset="0" stop-color="#eee0cd"/><stop offset=".2" stop-color="#f4e8d8"/><stop offset=".82" stop-color="#d8c4ad"/><stop offset="1" stop-color="#bfa891"/>
    </linearGradient>
    <linearGradient id="letterL" x1="0" y1="0" x2="0" y2="1">
      <stop offset="0" stop-color="#e1423f"/><stop offset="1" stop-color="#a6242b"/>
    </linearGradient>
    <linearGradient id="letterR" x1="0" y1="0" x2="0" y2="1">
      <stop offset="0" stop-color="#c63238"/><stop offset="1" stop-color="#8b1b24"/>
    </linearGradient>
    <linearGradient id="fuseGrad" x1="0" y1="1" x2="1" y2="0">
      <stop offset="0" stop-color="#c9a67d"/><stop offset=".55" stop-color="#f0d7b0"/><stop offset="1" stop-color="#fff0d2"/>
    </linearGradient>
    <radialGradient id="topSocket" cx="50%" cy="45%" r="55%">
      <stop offset="0" stop-color="#fff1a8"/><stop offset=".55" stop-color="#ffc44f"/><stop offset="1" stop-color="#f07b2e"/>
    </radialGradient>
    <radialGradient id="sparkGlow" cx="50%" cy="50%" r="50%">
      <stop offset="0" stop-color="#ffb347" stop-opacity=".55"/><stop offset=".5" stop-color="#ff8a2e" stop-opacity=".2"/><stop offset="1" stop-color="#ff8a2e" stop-opacity="0"/>
    </radialGradient>
    <linearGradient id="topFrame" x1="0" y1="0" x2="1" y2="1">
      <stop offset="0" stop-color="#c22d33"/><stop offset="1" stop-color="#981c27"/>
    </linearGradient>
    <linearGradient id="topInset" x1="0" y1="0" x2="1" y2="1">
      <stop offset="0" stop-color="#f25a52"/><stop offset="1" stop-color="#d23438"/>
    </linearGradient>`;

  const c = S / 2;
  const top = `
        <rect x="22" y="22" width="${N(S - 44)}" height="${N(S - 44)}" rx="18" fill="url(#topFrame)"/>
        <rect x="24.5" y="24.5" width="${N(S - 49)}" height="${N(S - 49)}" rx="15.5" fill="none" stroke="#ffb3a3" stroke-opacity=".34" stroke-width="2.4"/>
        <rect x="36" y="36" width="${N(S - 72)}" height="${N(S - 72)}" rx="13" fill="url(#topInset)"/>
        <rect x="36" y="36" width="${N(S - 72)}" height="${N(S - 72)}" rx="13" fill="none" stroke="#8f1a24" stroke-opacity=".35" stroke-width="2.4"/>
        <path d="M 48 52 C 78 42 118 50 162 44" fill="none" stroke="#ffb4a3" stroke-opacity=".3" stroke-width="3" stroke-linecap="round"/>
        <circle cx="50" cy="50" r="4.2" fill="#ffd7c9" opacity=".55"/>
        <circle cx="${N(S - 50)}" cy="50" r="4.2" fill="#ffd7c9" opacity=".45"/>
        <circle cx="50" cy="${N(S - 50)}" r="4.2" fill="#ffd7c9" opacity=".4"/>
        <circle cx="${N(S - 50)}" cy="${N(S - 50)}" r="4.2" fill="#ffd7c9" opacity=".35"/>
        <circle cx="${N(c)}" cy="${N(c)}" r="28" fill="#6e1720"/>
        <circle cx="${N(c)}" cy="${N(c)}" r="21" fill="url(#topSocket)"/>
        <circle cx="${N(c)}" cy="${N(c)}" r="21" fill="none" stroke="#ffe1a8" stroke-opacity=".55" stroke-width="2.2"/>
        <circle cx="${N(c - 6)}" cy="${N(c - 7)}" r="5" fill="#fff7cf" opacity=".65"/>`;

  const stripeMarks = `
        <rect x="18" y="0" width="12" height="64" fill="#5e1219" opacity=".14"/>
        <rect x="18" y="140" width="12" height="64" fill="#5e1219" opacity=".14"/>
        <rect x="${N(S - 30)}" y="0" width="12" height="64" fill="#5e1219" opacity=".14"/>
        <rect x="${N(S - 30)}" y="140" width="12" height="64" fill="#5e1219" opacity=".14"/>
        <rect x="0" y="0" width="${N(S)}" height="14" fill="#ff9e8c" opacity=".12"/>`;

  const bandDetails = (letterFill: string, shadowFill: string, fold: string, mirror = false) => {
    const x0 = (S - 132) / 2;
    const highlights = `M ${N(x0 + 4)} 84 H ${N(x0 + 32)} M ${N(x0 + 51)} 84 H ${N(x0 + 67)} M ${N(x0 + 100)} 84 H ${N(x0 + 128)}`;
    const letters = `<g transform="translate(3.4 3.4)" opacity=".42">${tntWord(shadowFill)}</g>
        ${tntWord(letterFill)}
        <path d="${highlights}" fill="none" stroke="#ffffff" stroke-opacity=".16" stroke-width="1.6" stroke-linecap="round"/>`;
    // The right face's local +x runs away from the viewer, so mirror the lettering to read correctly.
    const word = mirror ? `<g transform="translate(${N(S)} 0) scale(-1 1)">${letters}</g>` : letters;
    return `
        <rect x="0" y="64" width="${N(S)}" height="76" fill="url(#band${mirror ? "R" : "L"})"/>
        <rect x="0" y="64" width="${N(S)}" height="5" fill="#ffffff" opacity=".32"/>
        <rect x="0" y="134" width="${N(S)}" height="6" fill="#7d6a58" opacity=".28"/>
        <path d="M 13 66 C 17 90 17 114 13 138" fill="none" stroke="${fold}" stroke-opacity=".4" stroke-width="2.4" stroke-linecap="round"/>
        <path d="M ${N(S - 13)} 66 C ${N(S - 17)} 90 ${N(S - 17)} 114 ${N(S - 13)} 138" fill="none" stroke="${fold}" stroke-opacity=".4" stroke-width="2.4" stroke-linecap="round"/>
        ${word}`;
  };

  const left = `
        ${stripeMarks}
        <rect x="0" y="56" width="${N(S)}" height="9" fill="#3f0c13" opacity=".22"/>
        ${bandDetails("url(#letterL)", "#6f1620", "#a58f79")}
        <rect x="0" y="140" width="${N(S)}" height="8" fill="#3f0c13" opacity=".2"/>`;

  const right = `
        ${stripeMarks}
        <rect x="0" y="56" width="${N(S)}" height="9" fill="#3f0c13" opacity=".26"/>
        ${bandDetails("url(#letterR)", "#5d111a", "#8f7a65", true)}
        <rect x="0" y="140" width="${N(S)}" height="8" fill="#27080c" opacity=".24"/>
        <rect x="0" y="0" width="${N(S)}" height="${N(G.sideH)}" fill="#16060a" opacity=".08"/>`;

  const socket = gTop(G, c, c);
  const sparkX = socket.x + 34;
  const sparkY = socket.y - 68;
  const global = `
    <g>
      <path d="M ${N(socket.x)} ${N(socket.y)} C ${N(socket.x - 4)} ${N(socket.y - 20)} ${N(socket.x + 24)} ${N(socket.y - 20)} ${N(socket.x + 28)} ${N(socket.y - 40)} C ${N(socket.x + 30)} ${N(socket.y - 50)} ${N(socket.x + 24)} ${N(socket.y - 56)} ${N(socket.x + 31)} ${N(socket.y - 66)}" fill="none" stroke="#4a1a1a" stroke-opacity=".35" stroke-width="13" stroke-linecap="round" transform="translate(2 4)"/>
      <path d="M ${N(socket.x)} ${N(socket.y)} C ${N(socket.x - 4)} ${N(socket.y - 20)} ${N(socket.x + 24)} ${N(socket.y - 20)} ${N(socket.x + 28)} ${N(socket.y - 40)} C ${N(socket.x + 30)} ${N(socket.y - 50)} ${N(socket.x + 24)} ${N(socket.y - 56)} ${N(socket.x + 31)} ${N(socket.y - 66)}" fill="none" stroke="url(#fuseGrad)" stroke-width="8" stroke-linecap="round"/>
      <path d="M ${N(socket.x - 1)} ${N(socket.y - 2)} C ${N(socket.x + 1)} ${N(socket.y - 16)} ${N(socket.x + 18)} ${N(socket.y - 20)} ${N(socket.x + 24)} ${N(socket.y - 34)}" fill="none" stroke="#fff7e3" stroke-opacity=".55" stroke-width="2.2" stroke-linecap="round"/>
      <circle cx="${N(socket.x + 2)}" cy="${N(socket.y - 2)}" r="5.5" fill="#5a2a1d"/>
      <circle cx="${N(sparkX - 2)}" cy="${N(sparkY + 2)}" r="36" fill="url(#sparkGlow)"/>
      <path d="M ${N(sparkX - 2)} ${N(sparkY - 15)} L ${N(sparkX + 3)} ${N(sparkY - 4)} L ${N(sparkX + 14)} ${N(sparkY + 2)} L ${N(sparkX + 4)} ${N(sparkY + 5)} L ${N(sparkX + 7)} ${N(sparkY + 16)} L ${N(sparkX - 3)} ${N(sparkY + 7)} L ${N(sparkX - 13)} ${N(sparkY + 10)} L ${N(sparkX - 6)} ${N(sparkY - 1)} L ${N(sparkX - 12)} ${N(sparkY - 11)} L ${N(sparkX - 1)} ${N(sparkY - 6)} Z" fill="#ffc94f"/>
      <path d="M ${N(sparkX - 2)} ${N(sparkY - 7)} L ${N(sparkX + 1)} ${N(sparkY - 2)} L ${N(sparkX + 6)} ${N(sparkY)} L ${N(sparkX + 1)} ${N(sparkY + 2)} L ${N(sparkX + 2)} ${N(sparkY + 8)} L ${N(sparkX - 2)} ${N(sparkY + 3)} L ${N(sparkX - 7)} ${N(sparkY + 5)} L ${N(sparkX - 3)} ${N(sparkY - 1)} L ${N(sparkX - 6)} ${N(sparkY - 5)} Z" fill="#fff4b5"/>
    </g>`;

  const afterOutline = `
    <g>
      <circle cx="${N(sparkX + 21)}" cy="${N(sparkY - 15)}" r="3.2" fill="#ffb347"/>
      <circle cx="${N(sparkX - 22)}" cy="${N(sparkY - 19)}" r="2.4" fill="#ffd76a" opacity=".9"/>
      <circle cx="${N(sparkX + 24)}" cy="${N(sparkY + 15)}" r="2.2" fill="#ff9a3d" opacity=".85"/>
    </g>`;

  return renderCube({
    slug: "tnt",
    title: "TNT",
    desc: "Vector voxel Minecraft TNT block with a cream label, bold TNT lettering and a lit fuse.",
    palette: {
      top: ["#ff6d60", "#ec4a46", "#d5383b"],
      left: ["#e24b44", "#c63436", "#b02a30"],
      right: ["#bd3939", "#9f2c31", "#892127"],
      outline: "#2b1014",
    },
    extraDefs,
    top,
    left,
    right,
    global,
    afterOutline,
  });
}

// ---------------------------------------------------------------------------
// 4. Chest
// ---------------------------------------------------------------------------

function chest(): string {
  const geo = geometry(68, 158);
  const H = geo.sideH;

  const extraDefs = `    <linearGradient id="lidTop" x1="0" y1="0" x2="1" y2="1">
      <stop offset="0" stop-color="#eab068"/><stop offset=".55" stop-color="#d0914d"/><stop offset="1" stop-color="#b6763c"/>
    </linearGradient>
    <linearGradient id="lidL" x1="0" y1="0" x2="0" y2="1">
      <stop offset="0" stop-color="#dda160"/><stop offset="1" stop-color="#ba7c43"/>
    </linearGradient>
    <linearGradient id="lidR" x1="0" y1="0" x2="0" y2="1">
      <stop offset="0" stop-color="#b77c4a"/><stop offset="1" stop-color="#905d36"/>
    </linearGradient>
    <linearGradient id="goldGrad" x1="0" y1="0" x2="1" y2="1">
      <stop offset="0" stop-color="#ffe995"/><stop offset=".5" stop-color="#f3ba4a"/><stop offset="1" stop-color="#c9832a"/>
    </linearGradient>
    <linearGradient id="goldGradDark" x1="0" y1="0" x2="1" y2="1">
      <stop offset="0" stop-color="#e8bf62"/><stop offset=".55" stop-color="#cf9538"/><stop offset="1" stop-color="#a16322"/>
    </linearGradient>
    <linearGradient id="seamShadow" x1="0" y1="0" x2="0" y2="1">
      <stop offset="0" stop-color="#1d0f08" stop-opacity=".42"/><stop offset="1" stop-color="#1d0f08" stop-opacity="0"/>
    </linearGradient>`;

  const top = `
        <rect x="11" y="11" width="${N(S - 22)}" height="${N(S - 22)}" rx="16" fill="#4a2d1a"/>
        <rect x="13.5" y="13.5" width="${N(S - 27)}" height="${N(S - 27)}" rx="14" fill="none" stroke="#ffd79a" stroke-opacity=".26" stroke-width="2.2"/>
        <rect x="21" y="21" width="${N(S - 42)}" height="${N(S - 42)}" rx="10" fill="url(#lidTop)"/>
        <rect x="21" y="21" width="${N(S - 42)}" height="${N(S - 42)}" rx="10" fill="none" stroke="#7f4d29" stroke-opacity=".45" stroke-width="2.4"/>
        <path d="M 28 86 H ${N(S - 28)}" fill="none" stroke="#8b5731" stroke-opacity=".45" stroke-width="2.6"/>
        <path d="M 28 89.5 H ${N(S - 28)}" fill="none" stroke="#ffe0ad" stroke-opacity=".2" stroke-width="2"/>
        <path d="M 28 146 H ${N(S - 28)}" fill="none" stroke="#8b5731" stroke-opacity=".45" stroke-width="2.6"/>
        <path d="M 28 149.5 H ${N(S - 28)}" fill="none" stroke="#ffe0ad" stroke-opacity=".2" stroke-width="2"/>
        <path d="M 40 52 C 72 42 110 56 152 46 C 168 42 178 44 186 48" fill="none" stroke="#ffe6ba" stroke-opacity=".3" stroke-width="3" stroke-linecap="round"/>
        <path d="M 38 122 C 66 112 100 124 132 116 C 152 110 170 116 186 112" fill="none" stroke="#8b5731" stroke-opacity=".25" stroke-width="2.6" stroke-linecap="round"/>
        <path d="M 44 178 C 80 168 116 182 158 172" fill="none" stroke="#ffe6ba" stroke-opacity=".22" stroke-width="3" stroke-linecap="round"/>`;

  const sideWood = (lidFill: string) => `
        <rect x="0" y="0" width="${N(S)}" height="46" fill="url(#${lidFill})"/>
        <path d="M 72 4 V 46 M 144 4 V 46" fill="none" stroke="#4a2a17" stroke-opacity=".32" stroke-width="2.4"/>
        <path d="M 74.5 4 V 46 M 146.5 4 V 46" fill="none" stroke="#ffe0ad" stroke-opacity=".12" stroke-width="1.8"/>
        <path d="M 10 22 C 42 14 74 26 108 20 C 150 12 182 22 206 18" fill="none" stroke="#ffe0ad" stroke-opacity=".16" stroke-width="2.6" stroke-linecap="round"/>
        <path d="M 0 46 H ${N(S)}" fill="none" stroke="#ffd79a" stroke-opacity=".36" stroke-width="2.2"/>
        <rect x="0" y="46" width="${N(S)}" height="12" fill="#2c180d"/>
        <rect x="0" y="58" width="${N(S)}" height="22" fill="url(#seamShadow)"/>
        <path d="M 72 58 V ${N(H - 4)} M 144 58 V ${N(H - 4)}" fill="none" stroke="#3d2213" stroke-opacity=".34" stroke-width="2.4"/>
        <path d="M 74.5 58 V ${N(H - 4)} M 146.5 58 V ${N(H - 4)}" fill="none" stroke="#ffe0ad" stroke-opacity=".12" stroke-width="1.8"/>
        <rect x="0" y="0" width="9" height="${N(H)}" fill="#2e190d" opacity=".32"/>
        <rect x="${N(S - 9)}" y="0" width="9" height="${N(H)}" fill="#2e190d" opacity=".3"/>
        <rect x="0" y="${N(H - 12)}" width="${N(S)}" height="12" fill="#2e190d" opacity=".38"/>
        <rect x="${N(S - 24)}" y="35" width="24" height="52" rx="9" fill="url(#goldGrad)" stroke="#5b3615" stroke-width="2.6"/>
        <rect x="${N(S - 20.5)}" y="38.8" width="19" height="44.4" rx="6" fill="none" stroke="#fff3bf" stroke-opacity=".5" stroke-width="2"/>
        <path d="M 19 78 C 52 68 86 82 122 74 C 154 66 184 78 206 72" fill="none" stroke="#ffdca4" stroke-opacity=".16" stroke-width="2.6" stroke-linecap="round"/>
        <path d="M 14 126 C 48 118 88 132 126 122 C 156 114 184 124 206 120" fill="none" stroke="#3a2012" stroke-opacity=".26" stroke-width="2.4" stroke-linecap="round"/>
        <circle cx="${N(S - 27)}" cy="43" r="3" fill="#7c4a16" opacity=".65"/>`;

  const left = sideWood("lidL");
  const right = sideWood("lidR").replace("url(#goldGrad)", "url(#goldGradDark)");

  const seamX = geo.C.x;
  const claspY = geo.UL.y + KY * S + 52;
  const global = `
    <g>
      <path d="M ${N(seamX)} ${N(claspY - 25)} L ${N(seamX + 20)} ${N(claspY + 1)} L ${N(seamX)} ${N(claspY + 27)} L ${N(seamX - 20)} ${N(claspY + 1)} Z" fill="#3a2113" opacity=".35" transform="translate(2.5 4)"/>
      <path d="M ${N(seamX)} ${N(claspY - 26)} L ${N(seamX + 21)} ${N(claspY + 1)} L ${N(seamX)} ${N(claspY + 28)} L ${N(seamX - 21)} ${N(claspY + 1)} Z" fill="url(#goldGrad)" stroke="#563213" stroke-width="2.8" stroke-linejoin="round"/>
      <path d="M ${N(seamX)} ${N(claspY - 20)} L ${N(seamX + 15)} ${N(claspY + 1)} L ${N(seamX + 11)} ${N(claspY + 6)} L ${N(seamX)} ${N(claspY - 8)} Z" fill="#fff2b8" opacity=".5"/>
      <circle cx="${N(seamX)}" cy="${N(claspY + 1)}" r="5.2" fill="#4d2c12"/>
      <rect x="${N(seamX - 1.8)}" y="${N(claspY + 2)}" width="3.6" height="10" rx="1.8" fill="#4d2c12"/>
      <circle cx="${N(seamX)}" cy="${N(claspY - 2)}" r="1.6" fill="#ffe8a3" opacity=".75"/>
    </g>`;

  return renderCube({
    slug: "chest",
    title: "Chest",
    desc: "Vector voxel Minecraft chest with oak planks, golden corner clasp and diamond keyhole.",
    geom: geo,
    palette: {
      top: ["#dca25c", "#c28648", "#ae713a"],
      left: ["#b97b42", "#a16837", "#8c572c"],
      right: ["#8d5b34", "#794b2b", "#653f23"],
      outline: "#2a190f",
    },
    extraDefs,
    top,
    left,
    right,
    global,
    shadow: { rx: 184, ry: 28, cy: geo.B.y + 3 },
  });
}

// ---------------------------------------------------------------------------
// 5. Crafting Table
// ---------------------------------------------------------------------------

function craftingTable(): string {
  const extraDefs = `    <linearGradient id="gridFrame" x1="0" y1="0" x2="1" y2="1">
      <stop offset="0" stop-color="#5b3822"/><stop offset="1" stop-color="#35200f"/>
    </linearGradient>
    <linearGradient id="cellGrad" x1="0" y1="0" x2="1" y2="1">
      <stop offset="0" stop-color="#f0c88d"/><stop offset="1" stop-color="#c9925a"/>
    </linearGradient>
    <linearGradient id="toolMetal" x1="0" y1="0" x2="1" y2="1">
      <stop offset="0" stop-color="#eef1f4"/><stop offset=".45" stop-color="#b9c2cd"/><stop offset="1" stop-color="#7d8896"/>
    </linearGradient>
    <linearGradient id="toolMetalDark" x1="0" y1="0" x2="0" y2="1">
      <stop offset="0" stop-color="#8994a3"/><stop offset="1" stop-color="#525c6b"/>
    </linearGradient>
    <linearGradient id="toolHandle" x1="0" y1="0" x2="1" y2="0">
      <stop offset="0" stop-color="#b97d49"/><stop offset=".5" stop-color="#996234"/><stop offset="1" stop-color="#6f4424"/>
    </linearGradient>
    <linearGradient id="toolWood" x1="0" y1="0" x2="1" y2="1">
      <stop offset="0" stop-color="#d3a066"/><stop offset="1" stop-color="#996538"/>
    </linearGradient>
    <linearGradient id="trimGrad" x1="0" y1="0" x2="0" y2="1">
      <stop offset="0" stop-color="#6f472c"/><stop offset="1" stop-color="#4f301c"/>
    </linearGradient>`;

  // 3x3 grid on the top face.
  const frameX = 22;
  const frameSize = S - 44;
  const pad = 7.5;
  const gap = 5;
  const cell = (frameSize - pad * 2 - gap * 2) / 3;
  let cells = "";
  const tints = [0.05, 0, 0.04, 0, 0.07, 0, 0.04, 0.02, 0.06];
  for (let r = 0; r < 3; r++) {
    for (let c = 0; c < 3; c++) {
      const i = r * 3 + c;
      const x = frameX + pad + c * (cell + gap);
      const y = frameX + pad + r * (cell + gap);
      cells += `
        <rect x="${N(x)}" y="${N(y)}" width="${N(cell)}" height="${N(cell)}" rx="5.5" fill="url(#cellGrad)"/>
        ${tints[i] > 0.001 ? `<rect x="${N(x)}" y="${N(y)}" width="${N(cell)}" height="${N(cell)}" rx="5.5" fill="#6f4424" opacity="${tints[i]}"/>` : ""}
        <rect x="${N(x + 2.2)}" y="${N(y + 2.2)}" width="${N(cell - 4.4)}" height="${N(cell - 4.4)}" rx="3.8" fill="none" stroke="#fff3d6" stroke-opacity=".3" stroke-width="1.6"/>
        <path d="M ${N(x + 6)} ${N(y + cell - 7)} H ${N(x + cell - 6)}" fill="none" stroke="#7b4a28" stroke-opacity=".28" stroke-width="2" stroke-linecap="round"/>`;
    }
  }

  const top = `
        <path d="M 10 34 C 46 24 86 38 126 28 C 154 22 180 28 206 24" fill="none" stroke="#ffe4ba" stroke-opacity=".24" stroke-width="3" stroke-linecap="round"/>
        <path d="M 10 186 C 48 178 82 190 120 182 C 154 174 184 184 208 178" fill="none" stroke="#7d4d2b" stroke-opacity=".25" stroke-width="2.6" stroke-linecap="round"/>
        <rect x="${frameX}" y="${frameX}" width="${N(frameSize)}" height="${N(frameSize)}" rx="13" fill="url(#gridFrame)"/>
        <rect x="${frameX + 2.6}" y="${frameX + 2.6}" width="${N(frameSize - 5.2)}" height="${N(frameSize - 5.2)}" rx="10.5" fill="none" stroke="#ffe0b0" stroke-opacity=".28" stroke-width="2"/>
${cells}
        <rect x="${frameX}" y="${frameX}" width="${N(frameSize)}" height="${N(frameSize)}" rx="13" fill="none" stroke="#2b180d" stroke-opacity=".65" stroke-width="2.6"/>
        <circle cx="${N(frameX + 12)}" cy="${N(frameX + 12)}" r="2.6" fill="#d8a86f" opacity=".65"/>
        <circle cx="${N(frameX + frameSize - 12)}" cy="${N(frameX + 12)}" r="2.6" fill="#d8a86f" opacity=".65"/>
        <circle cx="${N(frameX + 12)}" cy="${N(frameX + frameSize - 12)}" r="2.6" fill="#d8a86f" opacity=".65"/>
        <circle cx="${N(frameX + frameSize - 12)}" cy="${N(frameX + frameSize - 12)}" r="2.6" fill="#d8a86f" opacity=".65"/>`;

  const trim = `
        <rect x="0" y="0" width="${N(S)}" height="17" fill="url(#trimGrad)"/>
        <path d="M 0 17 H ${N(S)}" fill="none" stroke="#ffe0ae" stroke-opacity=".3" stroke-width="2"/>
        <rect x="0" y="186" width="${N(S)}" height="18" fill="#3f2615" opacity=".62"/>
        <path d="M 0 186 H ${N(S)}" fill="none" stroke="#ffe0ae" stroke-opacity=".18" stroke-width="2"/>`;

  const grainL = `
        <path d="M 20 34 C 40 28 54 40 68 34" fill="none" stroke="#ffdca8" stroke-opacity=".18" stroke-width="2.4" stroke-linecap="round"/>
        <path d="M 152 172 C 174 164 192 174 208 168" fill="none" stroke="#3f2414" stroke-opacity=".28" stroke-width="2.4" stroke-linecap="round"/>`;
  const grainR = `
        <path d="M 20 58 C 40 50 54 62 68 56" fill="none" stroke="#ffdca8" stroke-opacity=".13" stroke-width="2.4" stroke-linecap="round"/>
        <path d="M 94 176 C 124 168 156 180 196 170" fill="none" stroke="#2e1a0e" stroke-opacity=".3" stroke-width="2.4" stroke-linecap="round"/>`;

  const planks = `
        <path d="M 72 18 V 186 M 144 18 V 186" fill="none" stroke="#472a18" stroke-opacity=".4" stroke-width="2.6"/>
        <path d="M 74.6 18 V 186 M 146.6 18 V 186" fill="none" stroke="#ffdca8" stroke-opacity=".14" stroke-width="1.8"/>`;

  // Left face: saw + hammer.
  const saw = `
        <g>
          <path d="M 43 82 L 76 82 L 72 160 L 66 170 L 58 178 L 50 170 L 44 160 Z" fill="url(#toolMetal)" stroke="#4b5563" stroke-width="2.4" stroke-linejoin="round"/>
          <path d="M 46 86 L 50 158 L 55 168" fill="none" stroke="#ffffff" stroke-opacity=".55" stroke-width="2.6" stroke-linecap="round"/>
          <path d="M 72 96 L 78 100 L 71 107 L 77 113 L 70 120 L 76 127 L 69 134 L 75 141 L 68 148 L 72 157 L 65 165" fill="none" stroke="#4b5563" stroke-width="3.2" stroke-linejoin="round" stroke-linecap="round"/>
          <rect x="30" y="34" width="56" height="48" rx="15" fill="url(#toolHandle)" stroke="#4b2c17" stroke-width="2.6"/>
          <rect x="45" y="42" width="22" height="28" rx="11" fill="#3e2415"/>
          <path d="M 36 44 C 40 38 48 36 56 36" fill="none" stroke="#ffe2b4" stroke-opacity=".42" stroke-width="2.4" stroke-linecap="round"/>
        </g>`;
  const hammer = `
        <g>
          <rect x="148" y="62" width="18" height="112" rx="9" fill="url(#toolHandle)" stroke="#4b2c17" stroke-width="2.4"/>
          <rect x="148" y="140" width="18" height="22" rx="5" fill="#4d2f1b" opacity=".55"/>
          <path d="M 152.5 66 V 142" fill="none" stroke="#ffe2b4" stroke-opacity=".4" stroke-width="2.4" stroke-linecap="round"/>
          <rect x="120" y="34" width="74" height="40" rx="11" fill="url(#toolMetal)" stroke="#4b5563" stroke-width="2.6"/>
          <rect x="127" y="40" width="60" height="9" rx="4.5" fill="#ffffff" opacity=".35"/>
          <rect x="120" y="62" width="74" height="8" rx="4" fill="#4b5563" opacity=".35"/>
          <rect x="150" y="56" width="14" height="22" rx="3" fill="#6f7b8b" opacity=".5"/>
        </g>`;
  const left = `${trim}${planks}${grainL}${saw}${hammer}`;

  // Right face: chisel + wooden mallet.
  const chisel = `
        <g>
          <path d="M 52 116 L 68 116 L 72 162 L 60 172 L 48 162 Z" fill="url(#toolMetal)" stroke="#3d4653" stroke-width="2.4" stroke-linejoin="round"/>
          <path d="M 53 120 L 51 156 L 56 164" fill="none" stroke="#ffffff" stroke-opacity=".5" stroke-width="2.4" stroke-linecap="round"/>
          <rect x="46" y="38" width="28" height="76" rx="13" fill="url(#toolHandle)" stroke="#422717" stroke-width="2.5"/>
          <rect x="45" y="104" width="30" height="14" rx="4.5" fill="url(#toolMetalDark)" stroke="#3d4653" stroke-width="2.2"/>
          <path d="M 52 48 V 96" fill="none" stroke="#ffe2b4" stroke-opacity=".35" stroke-width="2.4" stroke-linecap="round"/>
        </g>`;
  const mallet = `
        <g>
          <rect x="156" y="82" width="18" height="96" rx="9" fill="url(#toolHandle)" stroke="#3f2516" stroke-width="2.4"/>
          <path d="M 160.5 88 V 144" fill="none" stroke="#ffe2b4" stroke-opacity=".32" stroke-width="2.4" stroke-linecap="round"/>
          <rect x="124" y="40" width="84" height="50" rx="14" fill="url(#toolWood)" stroke="#3f2516" stroke-width="2.6"/>
          <rect x="134" y="40" width="10" height="50" rx="4" fill="url(#toolMetalDark)" opacity=".9"/>
          <rect x="188" y="40" width="10" height="50" rx="4" fill="url(#toolMetalDark)" opacity=".9"/>
          <rect x="148" y="47" width="36" height="8" rx="4" fill="#ffe6ba" opacity=".3"/>
          <rect x="132" y="48" width="4" height="34" rx="2" fill="#ffffff" opacity=".34"/>
        </g>`;
  const right = `<g>${trim}${planks}${grainR}${chisel}${mallet}<rect x="0" y="0" width="${N(S)}" height="204" fill="#1a0e07" opacity=".07"/></g>`;

  return renderCube({
    slug: "crafting-table",
    title: "Crafting Table",
    desc: "Vector voxel Minecraft crafting table with a smooth 3x3 grid and hanging tools.",
    palette: {
      top: ["#d9a96d", "#c48f57", "#b27c47"],
      left: ["#b47c49", "#9c6539", "#875431"],
      right: ["#8a5936", "#764929", "#623b21"],
      outline: "#2e1c12",
    },
    extraDefs,
    top,
    left,
    right,
  });
}

// ---------------------------------------------------------------------------
// 6. Furnace
// ---------------------------------------------------------------------------

function furnace(): string {
  const H = 204;
  const archOuter = "M 40 184 V 92 A 68 68 0 0 1 176 92 V 184 Q 176 190 170 190 H 46 Q 40 190 40 184 Z";
  const archInner = "M 53 177 V 93 A 55 55 0 0 1 163 93 V 177 Q 163 182 158 182 H 58 Q 53 182 53 177 Z";

  const extraDefs = `    <clipPath id="archClip"><path d="${archInner}"/></clipPath>
    <linearGradient id="archFrame" x1="0" y1="0" x2="0" y2="1">
      <stop offset="0" stop-color="#434b58"/><stop offset="1" stop-color="#262c36"/>
    </linearGradient>
    <linearGradient id="archStoneHi" x1="0" y1="0" x2="0" y2="1">
      <stop offset="0" stop-color="#e4eaf1"/><stop offset="1" stop-color="#9ba6b4"/>
    </linearGradient>
    <linearGradient id="firebox" x1="0" y1="0" x2="0" y2="1">
      <stop offset="0" stop-color="#1b141a"/><stop offset=".55" stop-color="#35181a"/><stop offset="1" stop-color="#6b2c1c"/>
    </linearGradient>
    <radialGradient id="fireGlow" cx="50%" cy="62%" r="62%">
      <stop offset="0" stop-color="#ffb23e" stop-opacity=".95"/><stop offset=".42" stop-color="#ff7a2e" stop-opacity=".62"/><stop offset="1" stop-color="#c53f27" stop-opacity="0"/>
    </radialGradient>
    <linearGradient id="flameOuter" x1="0" y1="1" x2="0" y2="0">
      <stop offset="0" stop-color="#ff6a2c"/><stop offset=".55" stop-color="#ff9a35"/><stop offset="1" stop-color="#ffd35c"/>
    </linearGradient>
    <linearGradient id="flameInner" x1="0" y1="1" x2="0" y2="0">
      <stop offset="0" stop-color="#ffb33f"/><stop offset=".6" stop-color="#ffe17a"/><stop offset="1" stop-color="#fff7c9"/>
    </linearGradient>
    <linearGradient id="logGrad" x1="0" y1="0" x2="0" y2="1">
      <stop offset="0" stop-color="#a3663a"/><stop offset="1" stop-color="#5e3820"/>
    </linearGradient>
    <linearGradient id="logGradDark" x1="0" y1="0" x2="0" y2="1">
      <stop offset="0" stop-color="#7e4b2b"/><stop offset="1" stop-color="#442818"/>
    </linearGradient>
    <linearGradient id="fireArchFade" x1="0" y1="0" x2="0" y2="1">
      <stop offset="0" stop-color="#0b0709" stop-opacity=".62"/><stop offset=".5" stop-color="#0b0709" stop-opacity=".1"/><stop offset="1" stop-color="#0b0709" stop-opacity="0"/>
    </linearGradient>
    <radialGradient id="topSlab" cx="45%" cy="38%" r="75%">
      <stop offset="0" stop-color="#c6cfd9"/><stop offset=".6" stop-color="#a3aeba"/><stop offset="1" stop-color="#8b96a4"/>
    </radialGradient>`;

  const top = `
        <rect x="20" y="20" width="${N(S - 40)}" height="${N(S - 40)}" rx="15" fill="#6f7b8a" opacity=".55"/>
        <rect x="22" y="22" width="${N(S - 44)}" height="${N(S - 44)}" rx="14" fill="url(#topSlab)"/>
        <rect x="25" y="25" width="${N(S - 50)}" height="${N(S - 50)}" rx="12" fill="none" stroke="#eef3f8" stroke-opacity=".46" stroke-width="2.4"/>
        <rect x="38" y="38" width="${N(S - 76)}" height="${N(S - 76)}" rx="10" fill="none" stroke="#5e6977" stroke-opacity=".38" stroke-width="2.6"/>
        <path d="M 54 74 C 62 56 88 48 108 56 C 122 62 128 78 116 90 C 100 104 72 104 58 92 C 52 86 50 80 54 74 Z" fill="#eef3f8" opacity=".32"/>
        <path d="M 126 130 C 142 120 168 124 180 140 C 190 154 180 172 160 176 C 142 180 124 168 120 152 C 118 144 120 136 126 130 Z" fill="#5b6675" opacity=".2"/>
        <path d="M 64 164 C 76 154 96 156 106 168 C 112 176 104 188 88 190 C 72 192 58 180 64 164 Z" fill="#eef3f8" opacity=".22"/>
        <path d="M 154 46 C 168 48 180 56 186 68" fill="none" stroke="#e6edf3" stroke-opacity=".34" stroke-width="2.6" stroke-linecap="round"/>
        <path d="M 98 42 C 106 54 102 64 114 74 C 122 82 118 92 124 98" fill="none" stroke="#5d6877" stroke-opacity=".36" stroke-width="2.2" stroke-linecap="round"/>
        <path d="M 48 146 C 60 152 68 162 68 176" fill="none" stroke="#5d6877" stroke-opacity=".32" stroke-width="2.2" stroke-linecap="round"/>`;

  const stoneBricks = (tone: string) => `
        <g fill="#ffffff" fill-opacity="${tone}" stroke="#2c333e" stroke-opacity=".22" stroke-width="2">
          <rect x="8" y="52" width="27" height="52" rx="6"/>
          <rect x="8" y="110" width="27" height="68" rx="6"/>
          <rect x="${N(S - 35)}" y="52" width="27" height="58" rx="6"/>
          <rect x="${N(S - 35)}" y="116" width="27" height="62" rx="6"/>
          <rect x="46" y="8" width="${N(S - 92)}" height="14" rx="5"/>
        </g>
        <path d="M 10 74 C 18 68 26 72 33 68" fill="none" stroke="#2f3641" stroke-opacity=".22" stroke-width="2" stroke-linecap="round"/>
        <path d="M ${N(S - 32)} 92 C ${N(S - 22)} 86 ${N(S - 16)} 92 ${N(S - 10)} 88" fill="none" stroke="#2f3641" stroke-opacity=".22" stroke-width="2" stroke-linecap="round"/>
        <path d="M 12 150 C 20 144 28 150 33 146" fill="none" stroke="#2f3641" stroke-opacity=".22" stroke-width="2" stroke-linecap="round"/>`;

  const fire = (dark: boolean) => `
        <g clip-path="url(#archClip)">
          <rect x="50" y="36" width="116" height="150" fill="url(#firebox)"/>
          <ellipse cx="108" cy="166" rx="72" ry="54" fill="url(#fireGlow)"/>
          <g transform="rotate(-7 108 171)">
            <rect x="62" y="164" width="92" height="15" rx="7.5" fill="url(#logGrad)"/>
            <ellipse cx="149" cy="171.5" rx="5" ry="5.5" fill="#c68652" opacity=".7"/>
            <path d="M 70 168 H 134" fill="none" stroke="#ffbd6b" stroke-opacity=".35" stroke-width="2.2" stroke-linecap="round"/>
          </g>
          <g transform="rotate(8 108 172)">
            <rect x="68" y="166" width="84" height="14" rx="7" fill="url(#logGradDark)"/>
            <ellipse cx="73" cy="173" rx="4.6" ry="5" fill="#8f5a36" opacity=".75"/>
          </g>
          <path d="M 86 174 C 68 168 68 150 78 136 C 80 124 86 116 82 104 C 96 112 100 126 96 138 C 104 134 104 126 102 120 C 112 130 112 144 106 154 C 110 166 102 176 86 174 Z" fill="url(#flameOuter)" opacity="${dark ? ".82" : ".95"}"/>
          <path d="M 128 174 C 116 170 118 156 126 146 C 128 138 132 132 130 124 C 140 132 144 142 140 152 C 146 150 146 144 144 140 C 152 148 152 162 146 170 C 142 176 134 178 128 174 Z" fill="url(#flameOuter)" opacity="${dark ? ".78" : ".9"}"/>
          <path d="M 108 170 C 92 166 92 150 100 138 C 102 130 106 122 108 112 C 114 124 124 130 124 144 C 124 156 120 168 108 170 Z" fill="url(#flameInner)"/>
          <path d="M 108 168 C 101 165 102 155 106 148 C 108 144 109 140 110 136 C 114 143 117 148 116 156 C 116 162 113 167 108 168 Z" fill="#fff7cf" opacity=".9"/>
          <path d="M 30 30 H 190 V 96 H 30 Z" fill="url(#fireArchFade)"/>
          <circle cx="94" cy="118" r="2.4" fill="#ffd76a" opacity=".9"/>
          <circle cx="126" cy="108" r="2" fill="#ffc857" opacity=".85"/>
          <circle cx="116" cy="96" r="1.6" fill="#ffe58f" opacity=".75"/>
          <circle cx="84" cy="102" r="1.5" fill="#ffb84d" opacity=".7"/>
        </g>
        <path d="${archInner}" fill="none" stroke="#100c11" stroke-opacity=".65" stroke-width="3"/>
        <path d="M 56 94 A 52 52 0 0 1 98 42" fill="none" stroke="#ffcb78" stroke-opacity="${dark ? ".22" : ".32"}" stroke-width="2.6" stroke-linecap="round"/>`;

  const sideDetail = (tone: string, dark: boolean) => `
        ${stoneBricks(tone)}
        <path d="${archOuter}" fill="url(#archFrame)" stroke="#202630" stroke-width="3" stroke-linejoin="round"/>
        <path d="M 42 92 A 66 66 0 0 1 166 64" fill="none" stroke="#aeb9c6" stroke-opacity=".42" stroke-width="3" stroke-linecap="round"/>
        <path d="M 42 184 V 92 A 66 66 0 0 1 86 32" fill="none" stroke="#eef3f8" stroke-opacity=".25" stroke-width="2.4" stroke-linecap="round"/>
        <path d="${archInner}" fill="#1b141a"/>
        ${fire(dark)}
        <rect x="0" y="188" width="${N(S)}" height="16" fill="#1c222b" opacity=".25"/>`;

  const left = sideDetail("0.08", false);
  const right = `<g>${sideDetail("0.05", true)}<rect x="0" y="0" width="${N(S)}" height="${N(H)}" fill="#080b12" opacity=".08"/></g>`;

  return renderCube({
    slug: "furnace",
    title: "Furnace",
    desc: "Vector voxel Minecraft furnace with stone bricks and glowing arched fireboxes.",
    palette: {
      top: ["#aeb8c3", "#98a3b0", "#8792a0"],
      left: ["#87919e", "#727d8b", "#5f6a78"],
      right: ["#656e7c", "#535c6a", "#444c59"],
      outline: "#1d232d",
    },
    extraDefs,
    top,
    left,
    right,
    noBottomAo: true,
  });
}

// ---------------------------------------------------------------------------
// 7. Bookshelf
// ---------------------------------------------------------------------------

interface BookSpec {
  w: number;
  h: number;
  grad: string;
  band: "gold" | "cream" | "dark" | "none";
  label?: "gold" | "cream" | "dark" | "none";
  foil?: boolean;
}

function bookSpine(x: number, bottom: number, b: BookSpec): string {
  const top = bottom - b.h;
  const bandColor = b.band === "gold" ? "url(#foilGold)" : b.band === "cream" ? "#f1e2c4" : "#1c1418";
  const labelFill =
    b.label === "gold"
      ? "url(#foilGold)"
      : b.label === "cream"
        ? "#f3e5c9"
        : b.label === "dark"
          ? "#1e171b"
          : "none";
  let s = `
        <rect x="${N(x)}" y="${N(top)}" width="${N(b.w)}" height="${N(b.h)}" rx="4" fill="url(#${b.grad})" stroke="#120c0a" stroke-opacity=".42" stroke-width="1.8"/>
        <rect x="${N(x + 3.2)}" y="${N(top + 5)}" width="${N(Math.min(4.5, b.w * 0.18))}" height="${N(b.h - 10)}" rx="2.2" fill="#ffffff" opacity=".17"/>`;
  if (b.band !== "none") {
    s += `
        <rect x="${N(x + 2)}" y="${N(top + 9)}" width="${N(b.w - 4)}" height="5" rx="2.5" fill="${bandColor}" opacity=".9"/>
        <rect x="${N(x + 2)}" y="${N(bottom - 15)}" width="${N(b.w - 4)}" height="4.4" rx="2.2" fill="${bandColor}" opacity=".8"/>`;
  }
  if (b.label && b.label !== "none") {
    s += `<rect x="${N(x + 4.3)}" y="${N(top + b.h * 0.3)}" width="${N(b.w - 8.6)}" height="${N(b.h * 0.27)}" rx="2.4" fill="${labelFill}" opacity=".92"/>`;
  }
  if (b.foil) {
    s += `<path d="M ${N(x + b.w / 2)} ${N(top + b.h * 0.38)} l 4.2 5 l -4.2 5 l -4.2 -5 z" fill="#5a3a1f" opacity=".72"/>`;
  }
  return s;
}

function bookshelf(): string {
  const H = 204;
  const extraDefs = `    <linearGradient id="topPanel" x1="0" y1="0" x2="1" y2="1">
      <stop offset="0" stop-color="#e2b67b"/><stop offset=".55" stop-color="#cf9c62"/><stop offset="1" stop-color="#b98652"/>
    </linearGradient>
    <linearGradient id="cavity" x1="0" y1="0" x2="0" y2="1">
      <stop offset="0" stop-color="#2a1a10"/><stop offset="1" stop-color="#3d281a"/>
    </linearGradient>
    <linearGradient id="shelfWood" x1="0" y1="0" x2="0" y2="1">
      <stop offset="0" stop-color="#d8a76e"/><stop offset=".45" stop-color="#b27d4a"/><stop offset="1" stop-color="#84552f"/>
    </linearGradient>
    <linearGradient id="rowShade" x1="0" y1="0" x2="0" y2="1">
      <stop offset="0" stop-color="#0d0705" stop-opacity=".62"/><stop offset="1" stop-color="#0d0705" stop-opacity="0"/>
    </linearGradient>
    <linearGradient id="sideShade" x1="0" y1="0" x2="1" y2="0">
      <stop offset="0" stop-color="#0d0705" stop-opacity=".42"/><stop offset=".16" stop-color="#0d0705" stop-opacity="0"/><stop offset=".86" stop-color="#0d0705" stop-opacity="0"/><stop offset="1" stop-color="#0d0705" stop-opacity=".34"/>
    </linearGradient>
    <linearGradient id="railGrad" x1="0" y1="0" x2="0" y2="1">
      <stop offset="0" stop-color="#d9aa71"/><stop offset=".5" stop-color="#bd8953"/><stop offset="1" stop-color="#a06d3e"/>
    </linearGradient>
    <linearGradient id="foilGold" x1="0" y1="0" x2="1" y2="0">
      <stop offset="0" stop-color="#ffe9a6"/><stop offset=".5" stop-color="#e9b953"/><stop offset="1" stop-color="#c38c33"/>
    </linearGradient>
    <linearGradient id="bookIndigo" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="#8195dd"/><stop offset="1" stop-color="#4a5ea8"/></linearGradient>
    <linearGradient id="bookTeal" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="#7cd2d5"/><stop offset="1" stop-color="#3a8e97"/></linearGradient>
    <linearGradient id="bookSage" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="#a4d792"/><stop offset="1" stop-color="#5c9063"/></linearGradient>
    <linearGradient id="bookOchre" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="#f4cd7b"/><stop offset="1" stop-color="#c98a34"/></linearGradient>
    <linearGradient id="bookBrick" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="#f08d78"/><stop offset="1" stop-color="#b2473d"/></linearGradient>
    <linearGradient id="bookPlum" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="#c39bdc"/><stop offset="1" stop-color="#7d519a"/></linearGradient>
    <linearGradient id="bookCream" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="#f7ebd2"/><stop offset="1" stop-color="#cfb38b"/></linearGradient>
    <linearGradient id="bookNavy" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="#52638f"/><stop offset="1" stop-color="#2e3a5f"/></linearGradient>`;

  const top = `
        <rect x="11" y="11" width="${N(S - 22)}" height="${N(S - 22)}" rx="15" fill="#6e4527"/>
        <rect x="13.6" y="13.6" width="${N(S - 27.2)}" height="${N(S - 27.2)}" rx="13" fill="none" stroke="#ffe0ad" stroke-opacity=".28" stroke-width="2.2"/>
        <rect x="20" y="20" width="${N(S - 40)}" height="${N(S - 40)}" rx="10" fill="url(#topPanel)"/>
        <rect x="20" y="20" width="${N(S - 40)}" height="${N(S - 40)}" rx="10" fill="none" stroke="#7e4e2c" stroke-opacity=".4" stroke-width="2.4"/>
        <path d="M 24 80 H ${N(S - 24)} M 24 140 H ${N(S - 24)}" fill="none" stroke="#855530" stroke-opacity=".5" stroke-width="2.6"/>
        <path d="M 24 83.5 H ${N(S - 24)} M 24 143.5 H ${N(S - 24)}" fill="none" stroke="#ffe3b3" stroke-opacity=".24" stroke-width="2"/>
        <path d="M 38 48 C 72 38 108 54 146 44 C 164 40 178 44 188 48" fill="none" stroke="#ffebc7" stroke-opacity=".34" stroke-width="3" stroke-linecap="round"/>
        <path d="M 34 114 C 64 104 96 120 128 110 C 150 104 170 112 190 108" fill="none" stroke="#855530" stroke-opacity=".28" stroke-width="2.6" stroke-linecap="round"/>
        <path d="M 40 176 C 76 166 114 180 154 170 C 168 166 178 168 186 172" fill="none" stroke="#ffebc7" stroke-opacity=".26" stroke-width="3" stroke-linecap="round"/>
        <path d="M 56 66 C 66 58 78 58 88 64" fill="none" stroke="#855530" stroke-opacity=".28" stroke-width="2.4" stroke-linecap="round"/>
        <path d="M 142 196 C 152 188 164 188 174 194" fill="none" stroke="#855530" stroke-opacity=".24" stroke-width="2.4" stroke-linecap="round"/>`;

  const row1: BookSpec[] = [
    { w: 24, h: 56, grad: "bookIndigo", band: "gold", label: "none", foil: true },
    { w: 30, h: 63, grad: "bookOchre", band: "dark", label: "cream" },
    { w: 22, h: 50, grad: "bookTeal", band: "cream" },
    { w: 26, h: 64, grad: "bookBrick", band: "gold", label: "cream" },
    { w: 30, h: 55, grad: "bookSage", band: "gold", foil: true },
    { w: 24, h: 61, grad: "bookPlum", band: "dark", label: "gold" },
    { w: 28, h: 57, grad: "bookCream", band: "dark", label: "none" },
  ];
  // The last cream book is drawn by hand below so it gets indigo bands.
  const row1Svg: string[] = [];
  {
    let x = 8;
    const gap = 2.6;
    row1.forEach((b, i) => {
      if (i === 6) {
        const top = 96 - b.h;
        row1Svg.push(`
        <rect x="${N(x)}" y="${N(top)}" width="${N(b.w)}" height="${N(b.h)}" rx="4" fill="url(#bookCream)" stroke="#120c0a" stroke-opacity=".42" stroke-width="1.8"/>
        <rect x="${N(x + 3.2)}" y="${N(top + 5)}" width="4.5" height="${N(b.h - 10)}" rx="2.2" fill="#ffffff" opacity=".28"/>
        <rect x="${N(x + 2)}" y="${N(top + 9)}" width="${N(b.w - 4)}" height="5.4" rx="2.7" fill="url(#bookIndigo)"/>
        <rect x="${N(x + 2)}" y="${N(96 - 15)}" width="${N(b.w - 4)}" height="4.6" rx="2.3" fill="url(#bookIndigo)"/>
        <rect x="${N(x + 4.3)}" y="${N(top + b.h * 0.32)}" width="${N(b.w - 8.6)}" height="${N(b.h * 0.24)}" rx="2.4" fill="url(#bookBrick)" opacity=".88"/>`);
      } else {
        row1Svg.push(bookSpine(x, 96, b));
      }
      x += b.w + gap;
    });
  }

  const row2: BookSpec[] = [
    { w: 24, h: 58, grad: "bookBrick", band: "cream", foil: true },
    { w: 22, h: 66, grad: "bookTeal", band: "gold", label: "cream" },
    { w: 28, h: 52, grad: "bookPlum", band: "gold" },
    { w: 22, h: 62, grad: "bookCream", band: "dark", label: "none" },
    { w: 26, h: 56, grad: "bookIndigo", band: "gold", label: "gold" },
    { w: 20, h: 64, grad: "bookSage", band: "cream", foil: true },
  ];
  const row2Svg: string[] = [];
  {
    let x = 8;
    const gap = 2;
    row2.forEach((b, i) => {
      if (i === 3) {
        const top = 176 - b.h;
        row2Svg.push(`
        <rect x="${N(x)}" y="${N(top)}" width="${N(b.w)}" height="${N(b.h)}" rx="4" fill="url(#bookCream)" stroke="#120c0a" stroke-opacity=".42" stroke-width="1.8"/>
        <rect x="${N(x + 3.2)}" y="${N(top + 5)}" width="4.2" height="${N(b.h - 10)}" rx="2.1" fill="#ffffff" opacity=".3"/>
        <rect x="${N(x + 2)}" y="${N(top + 9)}" width="${N(b.w - 4)}" height="5.2" rx="2.6" fill="url(#bookNavy)"/>
        <rect x="${N(x + 2)}" y="${N(176 - 15)}" width="${N(b.w - 4)}" height="4.4" rx="2.2" fill="url(#bookNavy)"/>
        <rect x="${N(x + 4.2)}" y="${N(top + b.h * 0.32)}" width="${N(b.w - 8.4)}" height="${N(b.h * 0.26)}" rx="2.4" fill="url(#bookOchre)" opacity=".9"/>`);
      } else {
        row2Svg.push(bookSpine(x, 176, b));
      }
      x += b.w + gap;
    });

    // Horizontal stack on the right end of the second row.
    const stackX = 160;
    const stack: { y: number; h: number; grad: string; gradLight: string }[] = [
      { y: 165, h: 11, grad: "bookBrick", gradLight: "#f3a18e" },
      { y: 153.5, h: 11.5, grad: "bookNavy", gradLight: "#6a7dad" },
      { y: 142, h: 11.5, grad: "bookOchre", gradLight: "#f8d892" },
    ];
    for (const b of stack) {
      row2Svg.push(`
        <rect x="${stackX}" y="${b.y}" width="45" height="${b.h}" rx="3.6" fill="url(#${b.grad})" stroke="#120c0a" stroke-opacity=".46" stroke-width="1.8"/>
        <rect x="${stackX + 36}" y="${b.y + 1.8}" width="7.2" height="${b.h - 3.6}" rx="2.2" fill="#f2e3c8" opacity=".92"/>
        <rect x="${stackX + 5}" y="${b.y + 2.8}" width="24" height="2.2" rx="1.1" fill="${b.gradLight}" opacity=".5"/>
        <rect x="${stackX + 28}" y="${b.y + 3}" width="5" height="${b.h - 6}" rx="1.8" fill="url(#foilGold)" opacity=".85"/>`);
    }
  }

  const side = (leftSide: boolean) => `
        <rect x="0" y="0" width="${N(S)}" height="27" fill="url(#railGrad)"/>
        <path d="M 0 27 H ${N(S)}" fill="none" stroke="#2c1a0f" stroke-opacity=".65" stroke-width="3"/>
        <path d="M 0 5 H ${N(S)}" fill="none" stroke="#ffe5b7" stroke-opacity=".32" stroke-width="2.4"/>
        <path d="M 12 14 C 46 8 78 18 110 12 C 144 6 176 16 204 12" fill="none" stroke="#7c4d2b" stroke-opacity=".28" stroke-width="2.4" stroke-linecap="round"/>
        <rect x="8" y="30" width="${N(S - 16)}" height="146" fill="url(#cavity)"/>
        <path d="M 8 30 V 176 M ${N(S - 8)} 30 V 176" fill="none" stroke="#1a0f09" stroke-opacity=".7" stroke-width="5"/>
        <g>
${row1Svg.join("")}
        </g>
        <rect x="4" y="95" width="${N(S - 8)}" height="13" rx="4" fill="url(#shelfWood)"/>
        <path d="M 8 97.6 H ${N(S - 8)}" fill="none" stroke="#ffe9c1" stroke-opacity=".42" stroke-width="2"/>
        <path d="M 8 108 H ${N(S - 8)}" fill="none" stroke="#1a0d06" stroke-opacity=".45" stroke-width="4"/>
        <g>
${row2Svg.join("")}
        </g>
        <rect x="8" y="30" width="${N(S - 16)}" height="17" fill="url(#rowShade)"/>
        <rect x="8" y="108" width="${N(S - 16)}" height="22" fill="url(#rowShade)"/>
        <rect x="25" y="112" width="${N(S - 50)}" height="5" fill="#120906" opacity=".28" rx="2.5"/>
        <rect x="8" y="30" width="${N(S - 16)}" height="146" fill="url(#sideShade)"/>
        <rect x="0" y="176" width="${N(S)}" height="28" fill="url(#railGrad)"/>
        <path d="M 0 176 H ${N(S)}" fill="none" stroke="#ffe5b7" stroke-opacity=".34" stroke-width="2.2"/>
        <path d="M 0 180 H ${N(S)}" fill="none" stroke="#2c1a0f" stroke-opacity=".35" stroke-width="2.4"/>
        <path d="M 14 190 C 48 184 84 194 122 188 C 154 182 180 190 202 186" fill="none" stroke="#7c4d2b" stroke-opacity=".3" stroke-width="2.4" stroke-linecap="round"/>
        ${leftSide ? "" : `<rect x="0" y="0" width="${N(S)}" height="${N(H)}" fill="#150c07" opacity=".1"/>`}`;

  return renderCube({
    slug: "bookshelf",
    title: "Bookshelf",
    desc: "Vector voxel Minecraft bookshelf with oak planks, colorful book spines and gold foil details.",
    palette: {
      top: ["#d9aa70", "#c4915b", "#b17d4b"],
      left: ["#b88351", "#a26e40", "#8f5e37"],
      right: ["#8f5f3c", "#7a4d30", "#674027"],
      outline: "#2d1c12",
    },
    extraDefs,
    top,
    left: side(true),
    right: side(false),
    noBottomAo: true,
  });
}

// ---------------------------------------------------------------------------
// 8. Command Block
// ---------------------------------------------------------------------------

function commandBlock(): string {
  const c = S / 2;

  const extraDefs = `    <linearGradient id="panelTop" x1="0" y1="0" x2="1" y2="1">
      <stop offset="0" stop-color="#512a13"/><stop offset="1" stop-color="#2e160a"/>
    </linearGradient>
    <linearGradient id="panelSide" x1="0" y1="0" x2="1" y2="1">
      <stop offset="0" stop-color="#48230f"/><stop offset="1" stop-color="#281208"/>
    </linearGradient>
    <linearGradient id="plateTop" x1="0" y1="0" x2="1" y2="1">
      <stop offset="0" stop-color="#f6ae45"/><stop offset=".55" stop-color="#e18c2f"/><stop offset="1" stop-color="#c97424"/>
    </linearGradient>
    <radialGradient id="panelGlow" cx="50%" cy="50%" r="55%">
      <stop offset="0" stop-color="#ffb648" stop-opacity=".22"/><stop offset="1" stop-color="#ffb648" stop-opacity="0"/>
    </radialGradient>
    <linearGradient id="mint" x1="0" y1="0" x2="0" y2="1">
      <stop offset="0" stop-color="#a9f8c8"/><stop offset="1" stop-color="#2fbd7e"/>
    </linearGradient>
    <linearGradient id="cyan" x1="0" y1="0" x2="0" y2="1">
      <stop offset="0" stop-color="#a6f1ff"/><stop offset="1" stop-color="#2aa6d8"/>
    </linearGradient>
    <linearGradient id="rose" x1="0" y1="0" x2="0" y2="1">
      <stop offset="0" stop-color="#ffb3c0"/><stop offset="1" stop-color="#df4b6f"/>
    </linearGradient>
    <linearGradient id="amberGlow" x1="0" y1="0" x2="0" y2="1">
      <stop offset="0" stop-color="#fff1ad"/><stop offset="1" stop-color="#ffb23e"/>
    </linearGradient>
    <linearGradient id="creamGlow" x1="0" y1="0" x2="1" y2="1">
      <stop offset="0" stop-color="#fffbe8"/><stop offset="1" stop-color="#ffd57a"/>
    </linearGradient>`;

  const node = (x: number, y: number, grad: string, rot = 0) => `
        <g transform="rotate(${rot} ${N(x)} ${N(y)})">
          <rect x="${N(x - 10)}" y="${N(y - 10)}" width="20" height="20" rx="6" fill="#2a140a"/>
          <rect x="${N(x - 7.6)}" y="${N(y - 7.6)}" width="15.2" height="15.2" rx="4.6" fill="url(#${grad})"/>
          <rect x="${N(x - 5.2)}" y="${N(y - 5.8)}" width="6" height="2.6" rx="1.3" fill="#ffffff" opacity=".55"/>
        </g>`;

  const top = `
        <rect x="20" y="20" width="${N(S - 40)}" height="${N(S - 40)}" rx="17" fill="url(#panelTop)"/>
        <rect x="22.6" y="22.6" width="${N(S - 45.2)}" height="${N(S - 45.2)}" rx="14.4" fill="none" stroke="#ffd47a" stroke-opacity=".4" stroke-width="2.4"/>
        <rect x="34" y="34" width="${N(S - 68)}" height="${N(S - 68)}" rx="13" fill="url(#plateTop)"/>
        <rect x="34" y="34" width="${N(S - 68)}" height="${N(S - 68)}" rx="13" fill="none" stroke="#7c4117" stroke-opacity=".45" stroke-width="2.4"/>
        <circle cx="${N(c)}" cy="${N(c)}" r="66" fill="url(#panelGlow)"/>
        <path d="M ${N(c)} ${N(50)} V ${N(c)} M ${N(c)} ${N(c)} H 166 M ${N(c)} ${N(c)} V 166 M 50 ${N(c)} H ${N(c)}" fill="none" stroke="#6c3614" stroke-opacity=".5" stroke-width="5" stroke-linecap="round"/>
        ${node(c, 50, "mint")}
        ${node(166, c, "cyan", 45)}
        ${node(c, 166, "rose")}
        ${node(50, c, "amberGlow", 45)}
        <rect x="${N(c - 31)}" y="${N(c - 31)}" width="62" height="62" rx="15" fill="url(#panelTop)" stroke="#ffd06e" stroke-opacity=".8" stroke-width="3"/>
        <rect x="${N(c - 25.5)}" y="${N(c - 25.5)}" width="51" height="51" rx="10.5" fill="none" stroke="#ffb648" stroke-opacity=".26" stroke-width="2"/>
        <circle cx="43" cy="43" r="2.8" fill="#7d4118" opacity=".55"/>
        <circle cx="${N(S - 43)}" cy="43" r="2.8" fill="#7d4118" opacity=".55"/>
        <circle cx="43" cy="${N(S - 43)}" r="2.8" fill="#7d4118" opacity=".55"/>
        <circle cx="${N(S - 43)}" cy="${N(S - 43)}" r="2.8" fill="#7d4118" opacity=".55"/>
        <path d="M 48 154 C 84 144 128 158 168 148" fill="none" stroke="#ffe9b8" stroke-opacity=".26" stroke-width="3" stroke-linecap="round"/>`;

  const panelCommon = `
        <rect x="20" y="22" width="${N(S - 40)}" height="160" rx="15" fill="url(#panelSide)"/>
        <rect x="22.6" y="24.6" width="${N(S - 45.2)}" height="154.8" rx="12.4" fill="none" stroke="#ffd47a" stroke-opacity=".36" stroke-width="2.4"/>`;

  const led = (x: number, y: number, grad: string) => `
        <circle cx="${N(x)}" cy="${N(y)}" r="10" fill="url(#${grad})" opacity=".22"/>
        <circle cx="${N(x)}" cy="${N(y)}" r="5.6" fill="url(#${grad})" stroke="#1b0d07" stroke-opacity=".55" stroke-width="1.8"/>
        <circle cx="${N(x - 1.8)}" cy="${N(y - 1.9)}" r="1.6" fill="#ffffff" opacity=".72"/>`;

  const screen = (inner: string) => `
        <rect x="33" y="66" width="${N(S - 66)}" height="82" rx="11" fill="#1c0c07"/>
        <rect x="33" y="66" width="${N(S - 66)}" height="82" rx="11" fill="none" stroke="#ffcf6a" stroke-opacity=".28" stroke-width="2"/>
        <rect x="35.5" y="68.5" width="${N(S - 71)}" height="77" rx="9" fill="none" stroke="#000000" stroke-opacity=".35" stroke-width="2"/>
${inner}`;

  const tab = (x: number, y: number, w: number, h: number, grad: string, opacity = 1) =>
    `<rect x="${N(x)}" y="${N(y)}" width="${N(w)}" height="${N(h)}" rx="${N(h / 2)}" fill="url(#${grad})" opacity="${opacity}"/>`;

  // Left face: command prompt + status pills.
  const prompts = `
        ${screen(`
          <path d="M 55 88 L 80 108 L 55 128" fill="none" stroke="url(#creamGlow)" stroke-width="9" stroke-linecap="round" stroke-linejoin="round"/>
          <path d="M 94 128 H 128" fill="none" stroke="url(#creamGlow)" stroke-width="9" stroke-linecap="round"/>
          <rect x="136" y="121.5" width="8" height="13" rx="2" fill="#ffd57a" opacity=".8"/>
          <path d="M 40 78 H 168" fill="none" stroke="#ffffff" stroke-opacity=".05" stroke-width="2"/>
          <path d="M 40 104 H 168" fill="none" stroke="#ffffff" stroke-opacity=".05" stroke-width="2"/>
          <path d="M 40 130 H 168" fill="none" stroke="#ffffff" stroke-opacity=".05" stroke-width="2"/>`)}
        <g>
          ${tab(34, 160, 36, 8, "mint")}
          ${tab(76, 160, 36, 8, "cyan")}
          ${tab(118, 160, 36, 8, "rose")}
          ${tab(160, 160, 20, 8, "amberGlow", 0.9)}
        </g>`;

  const left = `
        ${panelCommon}
        ${led(43, 48, "mint")}
        ${led(62, 48, "amberGlow")}
        ${led(81, 48, "rose")}
        ${prompts}
        <circle cx="35" cy="37" r="2.4" fill="#ffd47a" opacity=".45"/>
        <circle cx="${N(S - 35)}" cy="37" r="2.4" fill="#ffd47a" opacity=".45"/>
        <circle cx="35" cy="166" r="2.4" fill="#ffd47a" opacity=".4"/>
        <circle cx="${N(S - 35)}" cy="166" r="2.4" fill="#ffd47a" opacity=".4"/>`;

  // Right face: data lines + toggle switches.
  const toggle = (x: number, grad: string, on: boolean) => `
        <rect x="${N(x)}" y="157" width="38" height="15" rx="7.5" fill="#1c0c07" stroke="#ffcf6a" stroke-opacity=".26" stroke-width="1.8"/>
        <circle cx="${N(on ? x + 26 : x + 12)}" cy="164.5" r="5.4" fill="url(#${grad})"/>
        <circle cx="${N((on ? x + 26 : x + 12) - 1.7)}" cy="162.7" r="1.6" fill="#ffffff" opacity=".75"/>`;

  const dataLines = `
        ${screen(`
          ${tab(48, 82, 44, 9, "cyan")}
          ${tab(98, 82, 28, 9, "amberGlow", 0.9)}
          ${tab(132, 82, 36, 9, "rose", 0.85)}
          ${tab(48, 100, 26, 9, "mint")}
          ${tab(80, 100, 54, 9, "rose", 0.92)}
          ${tab(140, 100, 24, 9, "creamGlow", 0.75)}
          ${tab(48, 118, 62, 9, "amberGlow", 0.9)}
          ${tab(116, 118, 30, 9, "cyan", 0.88)}
          ${tab(152, 118, 16, 9, "mint", 0.85)}`)}
        <g>
          ${toggle(34, "mint", true)}
          ${toggle(80, "cyan", false)}
          ${toggle(126, "rose", true)}
          ${toggle(168, "amberGlow", false)}
        </g>`;

  const right = `<g>${panelCommon}${led(43, 48, "rose")}${led(62, 48, "cyan")}${led(81, 48, "mint")}${dataLines}<circle cx="35" cy="37" r="2.4" fill="#ffd47a" opacity=".4"/><circle cx="${N(S - 35)}" cy="37" r="2.4" fill="#ffd47a" opacity=".4"/><circle cx="35" cy="166" r="2.4" fill="#ffd47a" opacity=".35"/><circle cx="${N(S - 35)}" cy="166" r="2.4" fill="#ffd47a" opacity=".35"/></g>`;

  // The prompt glyph is drawn upright in screen space so it stays legible on the top plane.
  const tc = gTop(G, c, c);
  const global = `
    <g>
      <path d="M ${N(tc.x - 16)} ${N(tc.y - 12)} L ${N(tc.x - 1)} ${N(tc.y)} L ${N(tc.x - 16)} ${N(tc.y + 12)}" fill="none" stroke="url(#creamGlow)" stroke-width="6.4" stroke-linecap="round" stroke-linejoin="round"/>
      <path d="M ${N(tc.x + 5)} ${N(tc.y + 12)} H ${N(tc.x + 17)}" fill="none" stroke="url(#creamGlow)" stroke-width="6.4" stroke-linecap="round"/>
    </g>`;

  const afterOutline = `
    <g>
      ${star4(gTop(G, c, 24).x + 30, gTop(G, c, 24).y - 12, 10, "#fff5cd", 0.85)}
    </g>`;

  return renderCube({
    slug: "command-block",
    title: "Command Block",
    desc: "Vector voxel Minecraft command block with glowing control nodes, terminal prompt and data lights.",
    palette: {
      top: ["#ffc15e", "#f3a13c", "#dd862d"],
      left: ["#dd8b33", "#c87628", "#b0611f"],
      right: ["#bb6b26", "#a35a1e", "#8c4817"],
      outline: "#38200e",
    },
    extraDefs,
    top,
    left,
    right,
    global,
    afterOutline,
  });
}

// ---------------------------------------------------------------------------
// Contact sheet preview
// ---------------------------------------------------------------------------

interface IconEntry {
  slug: string;
  name: string;
  tag: string;
  svg: string;
  center?: { x: number; y: number };
}

function previewSheet(entries: (IconEntry & { center: { x: number; y: number } })[]): string {
  const cols = 4;
  const rows = Math.ceil(entries.length / cols);
  const cellW = 380;
  const cellH = 384;
  const cardW = cellW - 22;
  const cardH = cellH - 24;
  const padX = 46;
  const padY = 124;
  const W = padX * 2 + cols * cellW;
  const Ht = padY + rows * cellH + 40;
  const iconScale = 0.56;

  const cards = entries
    .map((e, i) => {
      const col = i % cols;
      const row = Math.floor(i / cols);
      const x = padX + col * cellW;
      const y = padY + row * cellH;
      const scoped = inlineSvg(e.svg, e.slug);
      return `<g transform="translate(${x} ${y})">
        <rect x="0" y="0" width="${cardW}" height="${cardH}" rx="26" fill="url(#card)" stroke="#ffffff" stroke-opacity=".07" stroke-width="1.5"/>
        <g transform="translate(${N(cardW / 2 - 256 * iconScale)} 4) scale(${iconScale})">
          <g>${scoped}</g>
        </g>
        <text x="26" y="${cardH - 54}" font-family="ui-sans-serif, 'Segoe UI', sans-serif" font-size="21" font-weight="650" fill="#f2f4f7">${e.name}</text>
        <text x="26" y="${cardH - 29}" font-family="ui-monospace, 'Cascadia Code', Consolas, monospace" font-size="12.5" fill="#7d899b">${e.tag}</text>
      </g>`;
    })
    .join("\n");

  return `<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 ${W} ${Ht}" width="${W}" height="${Ht}">
  <!-- Generated by scripts/gen-block-icons.ts; do not edit by hand. -->
  <defs>
    <linearGradient id="bg" x1="0" y1="0" x2="1" y2="1">
      <stop offset="0" stop-color="#0e1116"/><stop offset="1" stop-color="#090b0f"/>
    </linearGradient>
    <linearGradient id="card" x1="0" y1="0" x2="0" y2="1">
      <stop offset="0" stop-color="#171c24"/><stop offset="1" stop-color="#11151b"/>
    </linearGradient>
    <radialGradient id="heroGlow" cx="50%" cy="50%" r="50%">
      <stop offset="0" stop-color="#3d508a" stop-opacity=".4"/><stop offset="1" stop-color="#3d508a" stop-opacity="0"/>
    </radialGradient>
  </defs>
  <rect width="${W}" height="${Ht}" fill="url(#bg)"/>
  <circle cx="120" cy="80" r="260" fill="url(#heroGlow)" opacity=".5"/>
  <text x="${padX}" y="62" font-family="ui-sans-serif, 'Segoe UI', sans-serif" font-size="34" font-weight="700" letter-spacing="-0.6" fill="#f2f4f7">Less Launcher — Block Icons</text>
  <text x="${padX}" y="92" font-family="ui-monospace, 'Cascadia Code', Consolas, monospace" font-size="14" fill="#8f9aa9">isometric vector voxels · 512 × 512 · transparent SVG · generated by scripts/gen-block-icons.ts</text>
  <rect x="${W - padX - 148}" y="40" width="148" height="34" rx="17" fill="#3d508a" fill-opacity=".35" stroke="#a7b8ea" stroke-opacity=".35"/>
  <text x="${W - padX - 74}" y="62" text-anchor="middle" font-family="ui-monospace, 'Cascadia Code', Consolas, monospace" font-size="13" fill="#c7d3f5">${entries.length} icons</text>
${cards}
</svg>
`;
}

// ---------------------------------------------------------------------------
// App icon: rounded graphite tile + hero grass block
// ---------------------------------------------------------------------------

function appIcon(grassSvg: string): string {
  const block = inlineSvg(grassSvg, "hero");
  return `<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 512 512" width="512" height="512" fill="none" role="img" aria-labelledby="title desc">
  <!-- Generated by scripts/gen-block-icons.ts; do not edit by hand. -->
  <title id="title">Less Launcher</title>
  <desc id="desc">Less Launcher app icon: an isometric vector grass block on a rounded graphite tile.</desc>
  <defs>
    <clipPath id="tileClip"><rect width="512" height="512" rx="116"/></clipPath>
    <linearGradient id="tileBg" x1="0" y1="0" x2="1" y2="1">
      <stop offset="0" stop-color="#27303f"/><stop offset=".5" stop-color="#141a23"/><stop offset="1" stop-color="#090c11"/>
    </linearGradient>
    <radialGradient id="glowIndigo" cx="50%" cy="50%" r="50%">
      <stop offset="0" stop-color="#5069b5" stop-opacity=".72"/><stop offset=".55" stop-color="#3d508a" stop-opacity=".3"/><stop offset="1" stop-color="#3d508a" stop-opacity="0"/>
    </radialGradient>
    <radialGradient id="glowGreen" cx="50%" cy="50%" r="50%">
      <stop offset="0" stop-color="#59b862" stop-opacity=".42"/><stop offset=".6" stop-color="#3f8d52" stop-opacity=".16"/><stop offset="1" stop-color="#3f8d52" stop-opacity="0"/>
    </radialGradient>
    <radialGradient id="floorShade" cx="50%" cy="50%" r="50%">
      <stop offset="0" stop-color="#04060a" stop-opacity=".55"/><stop offset=".6" stop-color="#04060a" stop-opacity=".24"/><stop offset="1" stop-color="#04060a" stop-opacity="0"/>
    </radialGradient>
    <linearGradient id="tileRim" x1="0" y1="0" x2="1" y2="1">
      <stop offset="0" stop-color="#ffffff" stop-opacity=".34"/><stop offset=".35" stop-color="#ffffff" stop-opacity=".08"/><stop offset=".75" stop-color="#000000" stop-opacity=".2"/><stop offset="1" stop-color="#000000" stop-opacity=".42"/>
    </linearGradient>
  </defs>
  <g clip-path="url(#tileClip)">
    <rect width="512" height="512" fill="url(#tileBg)"/>
    <circle cx="378" cy="118" r="270" fill="url(#glowIndigo)"/>
    <circle cx="196" cy="404" r="270" fill="url(#glowGreen)"/>
    <ellipse cx="256" cy="366" rx="236" ry="68" fill="url(#floorShade)"/>
    <ellipse cx="256" cy="356" rx="204" ry="58" fill="none" stroke="#c7d3f5" stroke-opacity=".1" stroke-width="2"/>
    <ellipse cx="256" cy="356" rx="242" ry="72" fill="none" stroke="#c7d3f5" stroke-opacity=".055" stroke-width="1.6"/>
    <path d="M 28 186 C 92 92 186 38 302 26" fill="none" stroke="#ffffff" stroke-opacity=".1" stroke-width="2.5" stroke-linecap="round"/>
    <g transform="translate(64 55) scale(.75)">
      ${block}
    </g>
    ${star4(420, 104, 15, "#d7e0fb", 0.95)}
    ${star4(438, 132, 6.5, "#c7d3f5", 0.8)}
    ${star4(86, 384, 11, "#d9f8b0", 0.9)}
    ${star4(112, 410, 5.5, "#d9f8b0", 0.7)}
    ${star4(424, 402, 7, "#c7d3f5", 0.75)}
    <circle cx="72" cy="124" r="3.6" fill="#a7b8ea" opacity=".7"/>
    <circle cx="448" cy="352" r="3" fill="#a7b8ea" opacity=".6"/>
    <circle cx="388" cy="80" r="2.6" fill="#ffffff" opacity=".55"/>
  </g>
  <rect x="4" y="4" width="504" height="504" rx="112" fill="none" stroke="url(#tileRim)" stroke-width="3"/>
</svg>
`;
}

// ---------------------------------------------------------------------------
// Build
// ---------------------------------------------------------------------------

const blocks: (IconEntry & { center: { x: number; y: number } })[] = [
  {
    slug: "grass-block",
    name: "Grass Block",
    tag: "meadow · dirt · organic fringe",
    svg: grassBlock(),
    center: { x: 256, y: 256 },
  },
  {
    slug: "diamond-ore",
    name: "Diamond Ore",
    tag: "stone · faceted cyan crystals",
    svg: diamondOre(),
    center: { x: 256, y: 256 },
  },
  {
    slug: "crafting-table",
    name: "Crafting Table",
    tag: "oak · 3×3 grid · tools",
    svg: craftingTable(),
    center: { x: 256, y: 256 },
  },
  {
    slug: "tnt",
    name: "TNT",
    tag: "crimson · cream band · lit fuse",
    svg: tnt(),
    center: { x: 256, y: 256 },
  },
  {
    slug: "chest",
    name: "Chest",
    tag: "oak · gold clasp · keyhole",
    svg: chest(),
    center: { x: 256, y: 260 },
  },
  {
    slug: "furnace",
    name: "Furnace",
    tag: "stone · arched firebox · fire",
    svg: furnace(),
    center: { x: 256, y: 256 },
  },
  {
    slug: "bookshelf",
    name: "Bookshelf",
    tag: "oak · book spines · foil",
    svg: bookshelf(),
    center: { x: 256, y: 256 },
  },
  {
    slug: "command-block",
    name: "Command Block",
    tag: "amber · prompt · data lights",
    svg: commandBlock(),
    center: { x: 256, y: 256 },
  },
];

mkdirSync(OUT_DIR, { recursive: true });
for (const b of blocks) {
  writeFileSync(join(OUT_DIR, `${b.slug}.svg`), b.svg, "utf8");
}
writeFileSync(join(OUT_DIR, "preview.svg"), previewSheet(blocks), "utf8");
writeFileSync(join(ROOT, "assets", "icons", "app-icon.svg"), appIcon(blocks[0].svg), "utf8");
console.log(`wrote ${blocks.length} block icons, preview.svg and app-icon.svg`);
