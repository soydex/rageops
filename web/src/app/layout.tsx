import type { Metadata } from "next";
import "./globals.css";

export const metadata: Metadata = {
  title: "rageops Radar — Observatoire Cfx.re, FiveM Enhanced & SixM",
  description:
    "Radar temps réel en Rust pour l'écosystème RAGE / Cfx.re : builds cfx-server Enhanced, diffs de natives, annonces officielles et adoption FR / Monde.",
};

export default function RootLayout({
  children,
}: Readonly<{
  children: React.ReactNode;
}>) {
  return (
    <html lang="fr" className="dark h-full antialiased">
      <head>
        <link rel="preconnect" href="https://fonts.googleapis.com" />
        <link
          rel="preconnect"
          href="https://fonts.gstatic.com"
          crossOrigin="anonymous"
        />
        <link
          rel="stylesheet"
          href="https://fonts.googleapis.com/css2?family=Doto:wght@500;700;800&family=Geist+Mono:wght@400;500;600&family=Geist:wght@400;500;600;700&display=swap"
        />
        <link
          rel="alternate"
          type="application/atom+xml"
          title="rageops Radar Atom Feed"
          href="/feed.xml"
        />
      </head>
      <body className="min-h-full bg-background text-foreground radar-grid-bg selection:bg-primary-500/30 selection:text-foreground">
        {children}
      </body>
    </html>
  );
}
