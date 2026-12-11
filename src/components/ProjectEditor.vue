<script setup lang="ts">
import { computed, shallowRef } from 'vue'
import { useI18n } from 'vue-i18n'
import { Dices, FolderOpen, ImagePlus, X } from '@lucide/vue'
import { open } from '@tauri-apps/plugin-dialog'
import type { ProjectBookmark } from '@/types/project'
import { formatProjectLabel, projectLabelForeground, projectLabelLineStyle, splitProjectLabelLines } from '@/utils/projectLabel'
import { useEscapeClose } from '@/composables/useEscapeClose'

const props = defineProps<{ project?: ProjectBookmark }>()
const emit = defineEmits<{ save: [project: ProjectBookmark]; cancel: [] }>()
const { t } = useI18n()
useEscapeClose(() => emit('cancel'))
const name = shallowRef(props.project?.name ?? '')
const path = shallowRef(props.project?.path ?? '')
const initials = shallowRef(props.project?.initials ?? '')
const iconDataUrl = shallowRef(props.project?.iconDataUrl ?? '')
const iconColor = shallowRef(props.project?.iconColor ?? '')
const error = shallowRef('')
const imageInput = shallowRef<HTMLInputElement | null>(null)
const title = computed(() => t(props.project ? 'projectEditor.editTitle' : 'projectEditor.addTitle'))
const nameMaxLength = computed(() => {
  const existingName = props.project?.name
  return existingName && name.value.trim() === existingName
    ? Math.max(16, Array.from(existingName).length)
    : 16
})
const previewLabel = computed(() => formatProjectLabel(initials.value || name.value) || t('common.project'))
const previewLabelLines = computed(() => splitProjectLabelLines(previewLabel.value))
const maxImageSize = 2 * 1024 * 1024
const colorPalettes = [
  {
    id: 'common', nameKey: 'palette.common', colors: [
      { value: '#c74750', nameKey: 'palette.red' }, { value: '#d55237', nameKey: 'palette.vermilion' },
      { value: '#c96a21', nameKey: 'palette.orange' }, { value: '#b78316', nameKey: 'palette.amber' },
      { value: '#899329', nameKey: 'palette.yellowGreen' }, { value: '#3f854a', nameKey: 'palette.green' },
      { value: '#16877f', nameKey: 'palette.cyan' }, { value: '#197f9f', nameKey: 'palette.teal' },
      { value: '#3569c6', nameKey: 'palette.blue' }, { value: '#7050ad', nameKey: 'palette.purple' },
    ],
  },
  {
    id: 'dopamine', nameKey: 'palette.dopamine', colors: [
      { value: '#ff1744', nameKey: 'palette.neonRed' }, { value: '#ff3d00', nameKey: 'palette.neonOrangeRed' },
      { value: '#ff9100', nameKey: 'palette.neonOrange' }, { value: '#ffc400', nameKey: 'palette.neonYellow' },
      { value: '#c6ff00', nameKey: 'palette.neonLime' }, { value: '#00e676', nameKey: 'palette.neonGreen' },
      { value: '#00e5ff', nameKey: 'palette.neonCyan' }, { value: '#00b8d4', nameKey: 'palette.neonTeal' },
      { value: '#2979ff', nameKey: 'palette.neonBlue' }, { value: '#d500f9', nameKey: 'palette.neonPurple' },
    ],
  },
] as const
type ColorPaletteId = typeof colorPalettes[number]['id']
const initialPalette = colorPalettes.find((palette) => palette.colors.some((color) => color.value === iconColor.value.toLowerCase()))
const activeColorPalette = shallowRef<ColorPaletteId>(initialPalette?.id ?? 'common')
const selectedColorPalette = computed(() => colorPalettes.find((palette) => palette.id === activeColorPalette.value) ?? colorPalettes[0])
const randomColorHistory = new Set<string>(iconColor.value ? [iconColor.value.toLowerCase()] : [])

function randomizeColor() {
  const channels = new Uint8Array(3)
  const linearize = (channel: number) => {
    const value = channel / 255
    return value <= 0.04045 ? value / 12.92 : ((value + 0.055) / 1.055) ** 2.4
  }

  while (true) {
    crypto.getRandomValues(channels)
    const [red, green, blue] = channels
    const chroma = Math.max(red, green, blue) - Math.min(red, green, blue)
    const luminance = 0.2126 * linearize(red) + 0.7152 * linearize(green) + 0.0722 * linearize(blue)
    const contrastWithWhite = 1.05 / (luminance + 0.05)
    if (chroma < 90 || contrastWithWhite < 4.5) continue

    const color = `#${Array.from(channels, (channel) => channel.toString(16).padStart(2, '0')).join('')}`
    if (color === iconColor.value.toLowerCase() || randomColorHistory.has(color)) continue
    randomColorHistory.add(color)
    iconColor.value = color
    return
  }
}

async function chooseDirectory() {
  const result = await open({ directory: true, multiple: false, title: t('projectEditor.chooseDirectoryTitle') })
  if (typeof result !== 'string') return
  path.value = result
  const segments = result.split(/[\\/]/).filter(Boolean)
  if (!name.value.trim()) name.value = segments[segments.length - 1] ?? ''
}

function chooseImage() {
  imageInput.value?.click()
}

function handleNameInput(event: Event) {
  const input = event.target as HTMLInputElement
  const keepsLegacyName = props.project?.name === input.value.trim()
  if (!keepsLegacyName) {
    const characters = Array.from(input.value)
    if (characters.length > 16) input.value = characters.slice(0, 16).join('')
  }
  name.value = input.value
  error.value = ''
}

function handleInitialsInput(event: Event) {
  const input = event.target as HTMLInputElement
  const characters = Array.from(input.value)
  if (characters.length > 12) input.value = characters.slice(0, 12).join('')
  initials.value = input.value
  error.value = ''
}

function loadImage(event: Event) {
  const input = event.target as HTMLInputElement
  const file = input.files?.[0]
  input.value = ''
  if (!file) return
  if (!['image/png', 'image/jpeg', 'image/webp'].includes(file.type)) {
    error.value = t('projectEditor.selectImageType')
    return
  }
  if (file.size > maxImageSize) {
    error.value = t('projectEditor.imageTooLarge')
    return
  }

  const reader = new FileReader()
  reader.addEventListener('load', () => {
    if (typeof reader.result === 'string') {
      iconDataUrl.value = reader.result
      error.value = ''
    }
  }, { once: true })
  reader.addEventListener('error', () => {
    error.value = t('projectEditor.imageReadFailed')
  }, { once: true })
  reader.readAsDataURL(file)
}

function save() {
  const normalizedName = name.value.trim()
  if (!normalizedName) { error.value = t('projectEditor.enterName'); return }
  const keepsExistingName = props.project?.name === normalizedName
  const normalizedNameLength = Array.from(normalizedName).length
  if (!keepsExistingName && !(normalizedNameLength >= 2 && normalizedNameLength <= 16)) {
    error.value = t('projectEditor.nameLength')
    return
  }
  const normalizedInitials = initials.value.trim().replace(/\s+/gu, ' ')
  const initialsLength = Array.from(normalizedInitials).length
  const keepsLegacyInitials = props.project?.initials === normalizedInitials && initialsLength < 2
  if (initialsLength > 0 && !(initialsLength >= 2 && initialsLength <= 12) && !keepsLegacyInitials) {
    error.value = t('projectEditor.initialsLength')
    return
  }
  if (!path.value.trim()) { error.value = t('projectEditor.selectPath'); return }
  emit('save', {
    id: props.project?.id ?? crypto.randomUUID(),
    name: normalizedName,
    path: path.value,
    initials: formatProjectLabel(normalizedInitials) || undefined,
    iconPath: props.project?.iconPath,
    iconDataUrl: iconDataUrl.value || undefined,
    iconColor: iconColor.value || undefined,
    commands: props.project?.commands ?? [],
  })
}
</script>

<template>
  <div class="dialog-backdrop">
    <form class="dialog-card" role="dialog" aria-modal="true" :aria-label="title" @submit.prevent="save">
      <header class="dialog-header"><div><p class="eyebrow">{{ t('projectEditor.eyebrow') }}</p><h2>{{ title }}</h2></div><button class="icon-button dialog-close-button" type="button" :aria-label="t('common.close')" :title="t('common.close')" @mousedown.stop @click.stop="emit('cancel')"><X :size="22" /></button></header>
      <label class="field-label">{{ t('projectEditor.name') }} <span class="field-note">{{ t('projectEditor.nameHint') }}</span><input :value="name" autofocus :maxlength="nameMaxLength" :placeholder="t('projectEditor.namePlaceholder')" @input="handleNameInput" /></label>
      <label class="field-label">{{ t('projectEditor.path') }}<div class="field-with-button"><input v-model="path" :placeholder="t('projectEditor.pathPlaceholder')" /><button class="secondary-button folder-button" type="button" @click="chooseDirectory"><FolderOpen :size="16" />{{ t('projectEditor.chooseDirectory') }}</button></div></label>
      <label class="field-label">{{ t('projectEditor.initials') }} <span class="field-note">{{ t('projectEditor.initialsHint') }}</span><input :value="initials" maxlength="12" :placeholder="t('projectEditor.initialsPlaceholder')" @input="handleInitialsInput" /></label>
      <div class="field-label project-icon-field">
        <span>{{ t('projectEditor.image') }} <span class="field-note">{{ t('projectEditor.imageHint') }}</span></span>
        <input ref="imageInput" class="visually-hidden" type="file" accept="image/png,image/jpeg,image/webp" @change="loadImage" />
        <div class="project-icon-picker">
          <div class="project-icon-preview-wrap">
            <div class="project-icon-preview" :style="{ backgroundColor: iconColor || '#536d9e', color: projectLabelForeground(iconColor || '#536d9e') }" :aria-label="t('projectEditor.preview')">
              <img v-if="iconDataUrl" :src="iconDataUrl" :alt="t('projectEditor.imagePreview')" />
              <span v-else class="project-tile-label">
                <span v-for="(line, lineIndex) in previewLabelLines" :key="lineIndex" class="project-tile-label-line" :style="projectLabelLineStyle(line, 40, 9)">{{ line }}</span>
              </span>
            </div>
            <button class="project-icon-random" type="button" :title="t('projectEditor.randomTitle')" :aria-label="t('projectEditor.random')" @click="randomizeColor"><Dices :size="12" /></button>
          </div>
          <button class="secondary-button" type="button" @click="chooseImage"><ImagePlus :size="16" />{{ t('projectEditor.chooseImage') }}</button>
          <button v-if="iconDataUrl" class="secondary-button remove-icon-button" type="button" @click="iconDataUrl = ''">{{ t('projectEditor.removeImage') }}</button>
        </div>
        <div class="project-color-row">
          <div class="project-color-modes" role="group" :aria-label="t('projectEditor.paletteLabel')">
            <button
              v-for="palette in colorPalettes"
              :key="palette.id"
              class="project-color-mode"
              :class="{ selected: activeColorPalette === palette.id }"
              type="button"
              :aria-pressed="activeColorPalette === palette.id"
              @click="activeColorPalette = palette.id"
            >{{ t(palette.nameKey) }}</button>
          </div>
          <div class="project-color-grid" role="group" :aria-label="t(selectedColorPalette.nameKey)">
            <button
              v-for="color in selectedColorPalette.colors"
              :key="color.value"
              class="project-color-swatch"
              :class="{ selected: iconColor.toLowerCase() === color.value }"
              :style="{ backgroundColor: color.value }"
              type="button"
              :aria-label="t('projectEditor.chooseColor', { name: t(color.nameKey) })"
              :aria-pressed="iconColor.toLowerCase() === color.value"
              :title="t(color.nameKey)"
              @click="iconColor = color.value"
            />
          </div>
        </div>
      </div>
      <p v-if="error" class="form-error" role="alert">{{ error }}</p>
      <footer class="dialog-actions"><button class="secondary-button" type="button" @click="emit('cancel')">{{ t('common.cancel') }}</button><button class="primary-button" type="submit">{{ t('projectEditor.save') }}</button></footer>
    </form>
  </div>
</template>
