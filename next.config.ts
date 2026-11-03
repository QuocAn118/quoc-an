import type { NextConfig } from "next";

const nextConfig: NextConfig = {
  output: "standalone",
  // assets are already-optimised AVIF/WebP from the source CDN; skip re-encoding the 2560px frames
  images: { unoptimized: true },
};

export default nextConfig;
