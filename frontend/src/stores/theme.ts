import { defineStore } from 'pinia'
import { useDark, useToggle } from '@vueuse/core'

export const useThemeStore = defineStore('theme', () => {
  // Automatically syncs with browser/OS prefers-color-scheme when no manual override is stored
  const isDark = useDark({
    storageKey: 'yaet_theme_mode',
  })
  const toggleTheme = useToggle(isDark)

  return {
    isDark,
    toggleTheme,
  }
})
