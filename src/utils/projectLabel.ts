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
