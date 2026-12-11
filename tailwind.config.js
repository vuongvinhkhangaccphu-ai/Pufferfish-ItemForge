/** @type {import('tailwindcss').Config} */
export default {
  content: ["./index.html", "./src/**/*.{js,ts,jsx,tsx}"],
  theme: {
    extend: {
      colors: {
        slatebg: "#0B0F17",
        surface: "#111827",
        panel: "#151C2C",
        borderline: "#1E293B",
        amberforge: "#F59E0B",
        emeraldok: "#10B981",
        roseerr: "#F43F5E",
      },
      fontFamily: {
        sans: ["Inter", "Segoe UI", "system-ui", "sans-serif"],
        mono: ["JetBrains Mono", "Cascadia Code", "Consolas", "monospace"],
      },
    },
  },
  plugins: [],
};
