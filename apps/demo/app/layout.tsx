import type { Metadata } from "next";
import type { ReactNode } from "react";
import "./globals.css";

export const metadata: Metadata = {
  title: "kairo · Aerodrome policy replay",
  description:
    "Replay three sample Aerodrome policy decisions without signing in, or try the read-only kairo agent on Aomi staging.",
  icons: { icon: "/icon.svg" },
};

export default function RootLayout({ children }: { children: ReactNode }) {
  return (
    <html lang="en">
      <body>{children}</body>
    </html>
  );
}
