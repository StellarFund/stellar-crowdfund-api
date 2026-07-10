import type { Config } from "tailwindcss";

const config: Config = {
  darkMode: "class",
  content: [
    "./app/**/*.{ts,tsx,mdx}",
    "./components/**/*.{ts,tsx}",
  ],
  theme: {
    extend: {
      colors: {
        brand: {
          50: "#eef4ff",
          100: "#dce8ff",
          200: "#b6d1ff",
          300: "#84b0ff",
          400: "#4f83ff",
          500: "#2657f5",
          600: "#1a3fd1",
          700: "#1830a3",
          800: "#182a80",
          900: "#182765",
        },
      },
    },
  },
  plugins: [],
};

export default config;
