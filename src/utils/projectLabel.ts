export function formatProjectLabel(value: string): string {
  return Array.from(value.trim().replace(/\s+/gu, ' '))
    .slice(0, 12)
    .join('')
    .toUpperCase()
}

export function splitProjectLabelLines(value: string): string[] {
  const words = value.trim().replace(/\s+/gu, ' ').split(' ').filter(Boolean)
  if (words.length <= 1) return words

  const lengthOf = (items: string[]) => Array.from(items.join(' ')).length
  let splitAt = 1
  let smallestDifference = Number.POSITIVE_INFINITY
  for (let index = 1; index < words.length; index += 1) {
    const firstLineLength = lengthOf(words.slice(0, index))
    const secondLineLength = lengthOf(words.slice(index))
    const difference = Math.abs(firstLineLength - secondLineLength)
    if (difference < smallestDifference) {
      smallestDifference = difference
      splitAt = index
    }
  }

  return [words.slice(0, splitAt).join(' '), words.slice(splitAt).join(' ')]
}

export function projectLabelLineStyle(value: string, availableWidth = 36, compactFontSize = 8) {
  const fullWidthCharacter = /[\p{Script=Han}\p{Script=Hiragana}\p{Script=Katakana}\p{Script=Hangul}]/u
  const estimateWidth = (fontSize: number) => Array.from(value).reduce((width, character) => {
    if (/\s/u.test(character)) return width + fontSize * 0.35
    return width + fontSize * (fullWidthCharacter.test(character) ? 1 : 0.58)
  }, 0)

  let fontSize = 11
  let width = estimateWidth(fontSize)
  if (width > availableWidth) {
    fontSize = compactFontSize
    width = estimateWidth(fontSize)
  }
  const scale = width > availableWidth ? availableWidth / width : 1
  return { fontSize: `${fontSize}px`, transform: `scaleX(${scale})` }
}

export function projectLabelForeground(background: string): string {
  const normalized = background.trim().toLowerCase()
  let channels: [number, number, number] | undefined
  const hex = normalized.match(/^#([\da-f]{3}|[\da-f]{6})$/u)
  if (hex) {
    const value = hex[1].length === 3
      ? Array.from(hex[1], (channel) => channel + channel).join('')
      : hex[1]
    channels = [0, 2, 4].map((offset) => Number.parseInt(value.slice(offset, offset + 2), 16)) as [number, number, number]
  } else {
    const hsl = normalized.match(/^hsl\(\s*(-?[\d.]+)(?:deg)?\s+([\d.]+)%\s+([\d.]+)%\s*\)$/u)
    if (hsl) {
      const hue = ((Number(hsl[1]) % 360) + 360) % 360 / 360
      const saturation = Math.min(100, Number(hsl[2])) / 100
      const lightness = Math.min(100, Number(hsl[3])) / 100
      const chroma = (1 - Math.abs(2 * lightness - 1)) * saturation
      const segment = hue * 6
      const secondary = chroma * (1 - Math.abs(segment % 2 - 1))
      const rgb = segment < 1 ? [chroma, secondary, 0]
        : segment < 2 ? [secondary, chroma, 0]
          : segment < 3 ? [0, chroma, secondary]
            : segment < 4 ? [0, secondary, chroma]
              : segment < 5 ? [secondary, 0, chroma]
                : [chroma, 0, secondary]
      const offset = lightness - chroma / 2
      channels = rgb.map((channel) => Math.round((channel + offset) * 255)) as [number, number, number]
    }
  }

  if (!channels) return '#f4f6fb'
  const linearize = (channel: number) => {
    const value = channel / 255
    return value <= 0.04045 ? value / 12.92 : ((value + 0.055) / 1.055) ** 2.4
  }
  const luminance = 0.2126 * linearize(channels[0]) + 0.7152 * linearize(channels[1]) + 0.0722 * linearize(channels[2])
  const contrast = (foreground: number) => {
    const [lighter, darker] = [foreground, luminance].sort((left, right) => right - left)
    return (lighter + 0.05) / (darker + 0.05)
  }
  const darkSlateLuminance = 0.031
  return contrast(darkSlateLuminance) > contrast(1) ? '#293241' : '#f4f6fb'
}
