import type { MantineThemeOverride } from '@mantine/core';

export const installerTheme: MantineThemeOverride = {
  primaryColor: 'blue',
  defaultRadius: 'md',
  fontFamily: "'Shabnam', Vazirmatn, 'Segoe UI', sans-serif",
  components: {
    Button: {
      defaultProps: { variant: 'filled' },
    },
  },
};
