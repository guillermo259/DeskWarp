import type { Config } from 'tailwindcss';
import { colors } from './src/tokens/colors';
import { transitionDuration } from './src/tokens/motion';
import { borderRadius } from './src/tokens/radii';
import { boxShadow } from './src/tokens/shadows';
import { fontFamily, fontSize } from './src/tokens/typography';

export default {
  content: ['./index.html', './src/**/*.{ts,tsx}'],
  theme: {
    extend: {
      colors,
      fontFamily,
      fontSize,
      borderRadius,
      boxShadow,
      transitionDuration,
    },
  },
  plugins: [],
} satisfies Config;
