<script setup lang="ts">
import { computed, shallowRef } from 'vue'
import { FolderOpen, ImagePlus, Palette, X } from '@lucide/vue'
import { open } from '@tauri-apps/plugin-dialog'
import type { ProjectBookmark } from '@/types/project'
import { formatProjectLabel, isDenseProjectLabel, isSingleLineCjkLabel } from '@/utils/projectLabel'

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
const maxImageSize = 2 * 1024 * 1024
const colorPalettes = [
  {
    id: 'common', name: '常用', colors: [
      { value: '#c94e5a', name: '珊瑚红' }, { value: '#c04f35', name: '橘红' },
      { value: '#b5771f', name: '琥珀' }, { value: '#778c27', name: '橄榄绿' },
      { value: '#31834a', name: '森林绿' }, { value: '#147d70', name: '青绿' },
      { value: '#207d9c', name: '湖蓝' }, { value: '#3469c8', name: '蓝色' },
      { value: '#6658b8', name: '紫罗兰' }, { value: '#a8407a', name: '玫红' },
    ],
  },
  {
    id: 'dopamine', name: '多巴胺', colors: [
      { value: '#c9364d', name: '热情红' }, { value: '#c84024', name: '活力橙' },
      { value: '#aa6600', name: '明亮金' }, { value: '#768c00', name: '青柠绿' },
      { value: '#168752', name: '跃动绿' }, { value: '#087f73', name: '薄荷青' },
      { value: '#087c9d', name: '电光蓝' }, { value: '#2761c7', name: '亮蓝' },
      { value: '#7651cf', name: '梦幻紫' }, { value: '#ad3290', name: '糖果粉' },
    ],
  },
  {
    id: 'morandi', name: '莫兰迪', colors: [
      { value: '#7e5961', name: '灰玫瑰' }, { value: '#8c6254', name: '烟熏陶土' },
      { value: '#8a744c', name: '沙褐' }, { value: '#727a4c', name: '鼠尾草' },
      { value: '#55755f', name: '灰绿' }, { value: '#4e7473', name: '雾青' },
      { value: '#55727f', name: '石板蓝' }, { value: '#576887', name: '灰蓝' },
      { value: '#686486', name: '灰紫' }, { value: '#7c5f79', name: '藕紫' },
    ],
  },
] as const
type ColorPaletteId = typeof colorPalettes[number]['id']
const initialPalette = colorPalettes.find((palette) => palette.colors.some((color) => color.value === iconColor.value.toLowerCase()))
const activeColorPalette = shallowRef<ColorPaletteId>(initialPalette?.id ?? 'common')
const selectedColorPalette = computed(() => colorPalettes.find((palette) => palette.id === activeColorPalette.value) ?? colorPalettes[0])
const showRgbPanel = shallowRef(false)
const rgbChannelOptions = [{ key: 'r', label: 'R' }, { key: 'g', label: 'G' }, { key: 'b', label: 'B' }] as const
const rgbChannels = computed(() => {
  const hex = (iconColor.value || '#536d9e').replace('#', '')
  const value = Number.parseInt(hex, 16)
  return { r: (value >> 16) & 255, g: (value >> 8) & 255, b: value & 255 }
})

function setRgbChannel(channel: 'r' | 'g' | 'b', event: Event) {
  const input = event.target as HTMLInputElement
  const next = { ...rgbChannels.value, [channel]: Math.max(0, Math.min(255, Number(input.value) || 0)) }
  iconColor.value = `#${[next.r, next.g, next.b].map((value) => value.toString(16).padStart(2, '0')).join('')}`
}

function handleColorInput(event: Event) {
  iconColor.value = (event.target as HTMLInputElement).value
}

function randomizeColor() {
  const palette = colorPalettes.find((item) => item.id === activeColorPalette.value) ?? colorPalettes[0]
  const choices = palette.colors.filter((color) => color.value !== iconColor.value.toLowerCase())
  const random = new Uint32Array(1)
  crypto.getRandomValues(random)
  const limit = Math.floor(0x1_0000_0000 / choices.length) * choices.length
  let value = random[0]
  while (value >= limit) {
    crypto.getRandomValues(random)
    value = random[0]
  }
  iconColor.value = choices[value % choices.length].value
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
      <header class="dialog-header"><div><p class="eyebrow">PROJECT</p><h2>{{ title }}</h2></div><button class="icon-button" type="button" aria-label="关闭" @click="emit('cancel')"><X :size="19" /></button></header>
      <label class="field-label">项目名称 <span class="field-note">2–16 个字符</span><input :value="name" autofocus :maxlength="nameMaxLength" placeholder="例如 Nimbo" @input="handleNameInput" /></label>
      <label class="field-label">项目目录<div class="field-with-button"><input v-model="path" placeholder="选择一个本地项目文件夹" /><button class="secondary-button folder-button" type="button" @click="chooseDirectory"><FolderOpen :size="16" />选择目录</button></div></label>
      <label class="field-label">侧栏名称 <span class="field-note">可选，2–12 个字符；空格分隔</span><input :value="initials" maxlength="12" placeholder="例如 CO 多签" @input="handleInitialsInput" /></label>
      <div class="field-label project-icon-field">
        <span>项目图片 <span class="field-note">可选，PNG / JPG / WebP，最大 2 MB</span></span>
        <input ref="imageInput" class="visually-hidden" type="file" accept="image/png,image/jpeg,image/webp" @change="loadImage" />
        <div class="project-icon-picker">
          <div class="project-icon-preview" :style="{ backgroundColor: iconColor || '#536d9e' }" aria-label="项目图标预览">
            <img v-if="iconDataUrl" :src="iconDataUrl" alt="项目图片预览" />
            <span v-else class="project-tile-label" :class="{ dense: isDenseProjectLabel(previewLabel), 'single-line-cjk': isSingleLineCjkLabel(previewLabel) }">{{ previewLabel }}</span>
          </div>
          <button class="secondary-button" type="button" @click="chooseImage"><ImagePlus :size="16" />选择图片</button>
          <button v-if="iconDataUrl" class="secondary-button remove-icon-button" type="button" @click="iconDataUrl = ''">移除图片</button>
        </div>
        <div class="project-color-row">
          <span class="project-color-label">主题色</span>
          <button class="project-color-reset" :class="{ selected: !iconColor }" type="button" :aria-pressed="!iconColor" @click="iconColor = ''">自动</button>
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
          <button class="project-color-random" type="button" @click="randomizeColor">随机</button>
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
          <button class="project-color-rgb-toggle" :aria-expanded="showRgbPanel" type="button" @click="showRgbPanel = !showRgbPanel">
            <Palette :size="14" aria-hidden="true" />RGB 调色
          </button>
          <label class="project-color-custom" title="打开系统颜色面板">
            <Palette :size="15" aria-hidden="true" />
            <input :value="iconColor || '#536d9e'" type="color" aria-label="自定义主题色" @input="handleColorInput" />
          </label>
        </div>
        <div v-if="showRgbPanel" class="project-rgb-panel" aria-label="RGB 调色面板">
          <label v-for="channel in rgbChannelOptions" :key="channel.key" class="project-rgb-channel">
            <span>{{ channel.label }}</span>
            <input :value="rgbChannels[channel.key]" type="number" min="0" max="255" :aria-label="channel.label + ' 色值'" @input="setRgbChannel(channel.key, $event)" />
          </label>
          <code class="project-rgb-hex">{{ (iconColor || '#536d9e').toUpperCase() }}</code>
        </div>
      </div>
      <p v-if="error" class="form-error" role="alert">{{ error }}</p>
      <footer class="dialog-actions"><button class="secondary-button" type="button" @click="emit('cancel')">取消</button><button class="primary-button" type="submit">保存项目</button></footer>
    </form>
  </div>
</template>
