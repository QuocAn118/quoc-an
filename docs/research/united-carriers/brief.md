# United Carriers homepage clone: brief

Source: https://unitedcarriers.com/ (Webflow + custom Vite bundle: GSAP ScrollTrigger, Lenis, Three.js, Barba). Local route: `/` → `src/app/page.tsx` → `src/components/sites/united-carriers/Home.tsx`.

## Scale
1rem = 100vw / 172.8 on desktop (1728px design), 100vw / 76.8 on tablet, 100vw / 39.3 on mobile. 16-column grid, 2rem gap, 4rem side padding. Column n starts at 33 + (n-1)·86.9px at 1440.

## Sections (desktop source heights at 1440×900) → files
| Section | Source | Local |
|---|---|---|
| Header / news ticker | sticky, hides on scroll | `Header.tsx` |
| Hero: dot globe, labels, flight arcs | Three.js, world-atlas land-110m, tileDeg 1.2 | `HeroIntro.tsx`, `Globe.tsx` (Canvas 2D, data from `scripts/build-globe-data.py`) |
| Intro + count-up stats | 1435px | `HeroIntro.tsx` |
| Services: crane / "Our services" / road | 12144px; crane frames scrub +100vh→+450vh; truck frames bottom-180vh→bottom-100vh | `Services.tsx` (frames in `public/sites/united-carriers/frames/`) |
| Why us: ocean + ship + clouds | Three.js OceanScene + wake sim | `WhyTestimonials.tsx` (photo + wave video) |
| Testimonials: plane fly-over | sticky plane | `WhyTestimonials.tsx` |
| Partners / Insights / FAQ / CTA / Footer | static + hover/accordion | `Lower.tsx` |

## Assets
`scripts/download-united-carriers.py` → `public/sites/united-carriers/{img,fonts,video,frames}`; URL → path map in `asset-map.json`. Fonts: BT Steinhart (500/700), BT Steinhart Mono, Helvetica Neue (400/500) subsets from the source.

## Evidence
`shots/s-*` source, `shots/L-*` / `M-*` local; `scripts/compare-montage.mjs` builds side-by-side montages.
