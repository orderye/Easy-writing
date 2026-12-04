import colors from 'tailwindcss/colors';

/** @type {import('tailwindcss').Config} */
export default {
  content: [
    "./frontend/index.html",
    "./frontend/src/**/*.rs",
    "./js/src/**/*.js"
  ],
  darkMode: "class",
  theme: {
    extend: {
      colors: {
        slate: {
          ...colors.slate,
          750: '#334155',
          850: '#172033',
        },
      },
      spacing: {
        13: '3.25rem',
      },
      backdropBlur: {
        xs: '2px',
      },
      boxShadow: {
        xs: '0 1px 2px 0 rgb(0 0 0 / 0.05)',
        '2xs': '0 1px 2px 0 rgb(0 0 0 / 0.025)',
      },
    },
  },
  plugins: [
    ({ matchUtilities }) => {
      matchUtilities({
        outline: (value) => ({ outline: value }),
      }, { values: { hidden: '2px solid transparent' } });
    },
  ],
}
