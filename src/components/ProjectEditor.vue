<script setup lang="ts">
import { computed, shallowRef } from 'vue'
import { FolderOpen, ImagePlus, X } from '@lucide/vue'
import { open } from '@tauri-apps/plugin-dialog'
import type { ProjectBookmark } from '@/types/project'
import { formatProjectLabel, projectLabelForeground, projectLabelLineStyle, splitProjectLabelLines } from '@/utils/projectLabel'

const props = defineProps<{ project?: ProjectBookmark }>()
const emit = defineEmits<{ save: [project: ProjectBookmark]; cancel: [] }>()
const name = shallowRef(props.project?.name ?? '')
const path = shallowRef(props.project?.path ?? '')
const initials = shallowRef(props.project?.initials ?? '')
const iconDataUrl = shallowRef(props.project?.iconDataUrl ?? '')
const iconColor = shallowRef(props.project?.iconColor ?? '')
const error = shallowRef('')
const imageInput = shallowRef<HTMLInputElement | null>(null)
const title = computed(() => props.project ? '编辑项目' : '添加项目')
const nameMaxLength = computed(() => {
  const existingName = props.project?.name
  return existingName && name.value.trim() === existingName
    ? Math.max(16, Array.from(existingName).length)
    : 16
})
const previewLabel = computed(() => formatProjectLabel(initials.value || name.value) || '项目')
const previewLabelLines = computed(() => splitProjectLabelLines(previewLabel.value))
const maxImageSize = 2 * 1024 * 1024
const colorPalettes = [
  {
    id: 'common', name: '常用', colors: [
      { value: '#c74750', name: '赤红' }, { value: '#d55237', name: '朱红' },
      { value: '#c96a21', name: '橙色' }, { value: '#b78316', name: '琥珀黄' },
      { value: '#899329', name: '黄绿' }, { value: '#3f854a', name: '绿色' },
      { value: '#16877f', name: '青色' }, { value: '#197f9f', name: '青蓝' },
      { value: '#3569c6', name: '蓝色' }, { value: '#7050ad', name: '紫色' },
    ],
  },
  {
    id: 'dopamine', name: '多巴胺', colors: [
      { value: '#ff1744', name: '荧光红' }, { value: '#ff3d00', name: '荧光橙红' },
      { value: '#ff9100', name: '荧光橙' }, { value: '#ffc400', name: '荧光黄' },
      { value: '#c6ff00', name: '荧光黄绿' }, { value: '#00e676', name: '荧光绿' },
      { value: '#00e5ff', name: '荧光青' }, { value: '#00b8d4', name: '荧光青蓝' },
      { value: '#2979ff', name: '荧光蓝' }, { value: '#d500f9', name: '荧光紫' },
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
  const result = await open({ directory: true, multiple: false, title: '选择项目目录' })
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
    error.value = '请选择 PNG、JPG 或 WebP 图片'
    return
  }
  if (file.size > maxImageSize) {
    error.value = '图片不能超过 2 MB'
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
    error.value = '图片读取失败，请重新选择'
  }, { once: true })
  reader.readAsDataURL(file)
}

function save() {
  const normalizedName = name.value.trim()
  if (!normalizedName) { error.value = '请输入项目名称'; return }
  const keepsExistingName = props.project?.name === normalizedName
  const normalizedNameLength = Array.from(normalizedName).length
  if (!keepsExistingName && !(normalizedNameLength >= 2 && normalizedNameLength <= 16)) {
    error.value = '项目名称需为 2–16 个字符'
    return
  }
  const normalizedInitials = initials.value.trim().replace(/\s+/gu, ' ')
  const initialsLength = Array.from(normalizedInitials).length
  const keepsLegacyInitials = props.project?.initials === normalizedInitials && initialsLength < 2
  if (initialsLength > 0 && !(initialsLength >= 2 && initialsLength <= 12) && !keepsLegacyInitials) {
    error.value = '侧栏名称需为 2–12 个字符'
    return
  }
  if (!path.value.trim()) { error.value = '请选择项目目录'; return }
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
  <div class="dialog-backdrop" @click.self="emit('cancel')">
    <form class="dialog-card" role="dialog" aria-modal="true" :aria-label="title" @submit.prevent="save">
      <header class="dialog-header"><div><p class="eyebrow">PROJECT</p><h2>{{ title }}</h2></div><button class="icon-button dialog-close-button" type="button" aria-label="关闭" title="关闭" @mousedown.stop @click.stop="emit('cancel')"><X :size="22" /></button></header>
      <label class="field-label">项目名称 <span class="field-note">2–16 个字符</span><input :value="name" autofocus :maxlength="nameMaxLength" placeholder="例如 Nimbo" @input="handleNameInput" /></label>
      <label class="field-label">项目目录<div class="field-with-button"><input v-model="path" placeholder="选择一个本地项目文件夹" /><button class="secondary-button folder-button" type="button" @click="chooseDirectory"><FolderOpen :size="16" />选择目录</button></div></label>
      <label class="field-label">侧栏名称 <span class="field-note">可选，2–12 个字符；空格分隔</span><input :value="initials" maxlength="12" placeholder="例如 CO 多签" @input="handleInitialsInput" /></label>
      <div class="field-label project-icon-field">
        <span>项目图片 <span class="field-note">可选，PNG / JPG / WebP，最大 2 MB</span></span>
        <input ref="imageInput" class="visually-hidden" type="file" accept="image/png,image/jpeg,image/webp" @change="loadImage" />
        <div class="project-icon-picker">
          <div class="project-icon-preview" :style="{ backgroundColor: iconColor || '#536d9e', color: projectLabelForeground(iconColor || '#536d9e') }" aria-label="项目图标预览">
            <img v-if="iconDataUrl" :src="iconDataUrl" alt="项目图片预览" />
            <span v-else class="project-tile-label">
              <span v-for="(line, lineIndex) in previewLabelLines" :key="lineIndex" class="project-tile-label-line" :style="projectLabelLineStyle(line, 40, 9)">{{ line }}</span>
            </span>
          </div>
          <button class="secondary-button" type="button" @click="chooseImage"><ImagePlus :size="16" />选择图片</button>
          <button v-if="iconDataUrl" class="secondary-button remove-icon-button" type="button" @click="iconDataUrl = ''">移除图片</button>
        </div>
        <div class="project-color-row">
          <span class="project-color-label">主题色</span>
          <div class="project-color-modes" role="group" aria-label="选择主题色分类">
            <button
              v-for="palette in colorPalettes"
              :key="palette.id"
              class="project-color-mode"
              :class="{ selected: activeColorPalette === palette.id }"
              type="button"
              :aria-pressed="activeColorPalette === palette.id"
              @click="activeColorPalette = palette.id"
            >{{ palette.name }}</button>
          </div>
          <button class="project-color-random" type="button" title="从 RGB 色域生成新配色" @click="randomizeColor">随机 RGB</button>
          <div class="project-color-grid" role="group" :aria-label="selectedColorPalette.name + '主题色'">
            <button
              v-for="color in selectedColorPalette.colors"
              :key="color.value"
              class="project-color-swatch"
              :class="{ selected: iconColor.toLowerCase() === color.value }"
              :style="{ backgroundColor: color.value }"
              type="button"
              :aria-label="`选择${color.name}`"
              :aria-pressed="iconColor.toLowerCase() === color.value"
              :title="color.name"
              @click="iconColor = color.value"
            />
          </div>
        </div>
      </div>
      <p v-if="error" class="form-error" role="alert">{{ error }}</p>
      <footer class="dialog-actions"><button class="secondary-button" type="button" @click="emit('cancel')">取消</button><button class="primary-button" type="submit">保存项目</button></footer>
    </form>
  </div>
</template>
