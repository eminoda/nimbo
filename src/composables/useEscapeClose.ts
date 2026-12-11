import { onBeforeUnmount, onMounted } from 'vue'

/** Close an active dialog only through Escape, without letting the same key close underlying menus. */
export function useEscapeClose(onClose: () => void) {
  function handleKeydown(event: KeyboardEvent) {
    if (event.key !== 'Escape') return
    event.preventDefault()
    event.stopImmediatePropagation()
    onClose()
  }

  onMounted(() => window.addEventListener('keydown', handleKeydown, true))
  onBeforeUnmount(() => window.removeEventListener('keydown', handleKeydown, true))
}
