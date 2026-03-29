/** @type {import('tailwindcss').Config} */
export default {
  content: ['./index.html', './src/**/*.{vue,js,ts,jsx,tsx}'],
  theme: {
    extend: {
      colors: {
        'void-black': '#08080F',
        'void-purple': '#1A0A2E',
        'void-dark': '#0D0D1A',
        'neon-cyan': '#00FFFF',
        'neon-purple': '#9B30FF',
        'neon-green': '#39FF14',
        'hull-grey': '#4A5568',
        'hull-light': '#718096',
        'warning-red': '#FF2D55',
        'dominion-gold': '#FFD700',
        'collective-teal': '#00CED1',
        'silence-violet': '#8A2BE2',
      },
      fontFamily: {
        mono: ['"Courier New"', 'monospace'],
      },
    },
  },
  plugins: [],
}
