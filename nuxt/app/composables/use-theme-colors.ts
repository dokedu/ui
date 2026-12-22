import type { ThemePair } from "#/utils/theme-colors"

export function useThemeColors() {
  return useState<ThemePair | null>("dokedu-theme-colors", () => null)
}
