/** @type {import('tailwindcss').Config} */
export default {
  content: ['./index.html', './src/**/*.{ts,tsx}'],
  theme: {
    extend: {
      colors: {
        oled: '#060608',
        surface: {
          DEFAULT: '#18181B',
          elevated: '#1C1C20',
          deep: '#121215',
          track: '#2C2C30',
        },
        ink: {
          DEFAULT: '#FFFFFF',
          muted: '#8E8E93',
          dim: '#5A5A60',
        },
      },
      fontFamily: {
        sans: [
          'Inter',
          '-apple-system',
          'BlinkMacSystemFont',
          '"SF Pro Display"',
          '"Segoe UI"',
          'Roboto',
          'system-ui',
          'sans-serif',
        ],
      },
      borderRadius: {
        bento: '26px',
        'bento-lg': '28px',
      },
    },
  },
  plugins: [],
};
