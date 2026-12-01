export function formatProjectLabel(value: string): string {
  return Array.from(value.trim().replace(/\s+/gu, ' '))
    .slice(0, 12)
    .join('')
    .toUpperCase()
}

export function isDenseProjectLabel(value: string): boolean {
  const fullWidthCharacter = /[\p{Script=Han}\p{Script=Hiragana}\p{Script=Katakana}\p{Script=Hangul}]/u
  const estimatedWidth = Array.from(value).reduce((width, character) => {
    if (/\s/u.test(character)) return width + 3
    return width + (fullWidthCharacter.test(character) ? 11 : 6)
  }, 0)
  return estimatedWidth > 34
}

export function isSingleLineCjkLabel(value: string): boolean {
  const characters = Array.from(value.trim())
  return characters.length > 0
    && characters.length <= 4
    && characters.every((character) => /[\p{Script=Han}\p{Script=Hiragana}\p{Script=Katakana}\p{Script=Hangul}]/u.test(character))
}
