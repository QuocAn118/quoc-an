import type { Metadata } from "next";
import localFont from "next/font/local";
import "./globals.css";

const heading = localFont({
  src: [
    { path: "../../public/sites/united-carriers/fonts/btsteinhart-medium-subset.woff2", weight: "500" },
    { path: "../../public/sites/united-carriers/fonts/btsteinhart-bold-subset.woff2", weight: "700" },
  ],
  variable: "--uc-font-heading",
  fallback: ["Arial", "sans-serif"],
});

const body = localFont({
  src: [
    { path: "../../public/sites/united-carriers/fonts/helveticaneueroman-subset.woff2", weight: "400" },
    { path: "../../public/sites/united-carriers/fonts/helveticaneuemedium-subset.woff2", weight: "500" },
  ],
  variable: "--uc-font-body",
  fallback: ["Arial", "sans-serif"],
});

const mono = localFont({
  src: "../../public/sites/united-carriers/fonts/btsteinhart-regularmono-subset.woff2",
  weight: "400",
  variable: "--uc-font-mono",
  fallback: ["Arial", "sans-serif"],
});

export const metadata: Metadata = {
  title: "United Carriers | Global Freight Forwarding and Logistics",
  description: "Freight forwarding, land transport, and customs brokerage, unified across APAC under one accountable team.",
};

export default function RootLayout({
  children,
}: Readonly<{
  children: React.ReactNode;
}>) {
  return (
    <html lang="en" className={`${heading.variable} ${body.variable} ${mono.variable}`}>
      <body>{children}</body>
    </html>
  );
}
