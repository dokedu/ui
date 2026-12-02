const sizes: Record<string, string> = { lg: "Large", md: "Medium", sm: "Small", inline: "Inline" }

export function kitchenLabel(value: string) {
  return sizes[value] ?? value.charAt(0).toUpperCase() + value.slice(1).replaceAll("-", " ")
}
