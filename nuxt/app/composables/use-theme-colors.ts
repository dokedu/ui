import type { ThemeColors } from "#/utils/theme-colors"

export function useThemeColors() {
  return useState<ThemeColors | null>("dokedu-theme-colors", () => null)
}
