<script setup lang="ts">
import { nextTick, onBeforeUnmount, onMounted, shallowRef } from 'vue'
import { useI18n } from 'vue-i18n'
import { ChevronRight, Code2, FolderPlus, PanelLeftClose, Pencil, RefreshCw, Settings2, Trash2 } from '@lucide/vue'
import { nimboApi } from '@/services/tauri'
import { localizeError } from '@/i18n/errors'
import codexIcon from '@/assets/editors/codex.svg'
import cursorIcon from '@/assets/editors/cursor.png'
import vscodeIcon from '@/assets/editors/vscode.png'
import { useProjectReorder } from '@/composables/useProjectReorder'
import type { EditorId, InstalledEditor } from '@/types/editor'
import type { ProjectBookmark } from '@/types/project'
import { formatProjectLabel, projectLabelForeground, projectLabelLineStyle, splitProjectLabelLines } from '@/utils/projectLabel'

const { projects, selectedProjectId, runningProjectIds } = defineProps<{
  projects: ProjectBookmark[]
  selectedProjectId?: string
  runningProjectIds: string[]
}>()
const emit = defineEmits<{
  compact: []
  reorder: [projectOrder: string[]]
  select: [projectId: string]
  editProject: [projectId: string]
  deleteProject: [projectId: string]
  openInEditor: [projectId: string, editorId: EditorId]
  addProject: []
  openSettings: []
}>()
const { t } = useI18n()

const { draggingProjectId, pressedProjectId, dropPosition, tileStyle, startDrag, moveDrag, endDrag, cancelDrag, handleClick } =
  useProjectReorder(() => projects, (projectOrder) => emit('reorder', projectOrder))

const contextMenu = shallowRef<{ projectId: string; x: number; y: number }>()
const contextMenuElement = shallowRef<HTMLDivElement | null>(null)
const firstMenuAction = shallowRef<HTMLButtonElement | null>(null)
const ideSubmenuElement = shallowRef<HTMLDivElement | null>(null)
const ideSubmenuOpen = shallowRef(false)
const installedEditors = shallowRef<InstalledEditor[]>([])
const editorScanState = shallowRef<'idle' | 'loading' | 'ready' | 'failed'>('idle')
const editorScanError = shallowRef('')
const submenuOpensLeft = shallowRef(false)
let contextMenuGeneration = 0

const editorIcons: Record<EditorId, string> = {
  codex: codexIcon,
  vscode: vscodeIcon,
  cursor: cursorIcon,
}

const contextMenuWidth = 172
const contextMenuHeight = 160
const ideSubmenuWidth = 166

function selectProject(event: MouseEvent, projectId: string) {
  if (!handleClick(event)) emit('select', projectId)
}

function closeContextMenu() {
  contextMenuGeneration += 1
  contextMenu.value = undefined
  ideSubmenuOpen.value = false
}

async function openContextMenu(event: MouseEvent, projectId: string) {
  const margin = 8
  const x = Math.max(margin, Math.min(event.clientX, window.innerWidth - contextMenuWidth - margin))
  const generation = ++contextMenuGeneration
  contextMenu.value = {
    projectId,
    x,
    y: Math.max(margin, Math.min(event.clientY, window.innerHeight - contextMenuHeight - margin)),
  }
  submenuOpensLeft.value = x + contextMenuWidth + ideSubmenuWidth > window.innerWidth - margin
  ideSubmenuOpen.value = false
  installedEditors.value = []
  editorScanError.value = ''
  editorScanState.value = 'loading'
  void scanInstalledEditors(generation)
  await nextTick()
  firstMenuAction.value?.focus()
}

async function scanInstalledEditors(generation = contextMenuGeneration) {
  editorScanState.value = 'loading'
  editorScanError.value = ''
  try {
    const editors = await nimboApi.listInstalledEditors()
    if (generation !== contextMenuGeneration || !contextMenu.value) return
    installedEditors.value = editors
    editorScanState.value = 'ready'
  } catch (error) {
    if (generation !== contextMenuGeneration || !contextMenu.value) return
    editorScanError.value = localizeError(error)
    editorScanState.value = 'failed'
  }
}

function openProjectInEditor(editorId: EditorId) {
  if (!contextMenu.value) return
  emit('openInEditor', contextMenu.value.projectId, editorId)
  closeContextMenu()
}

async function openIdeSubmenu() {
  ideSubmenuOpen.value = true
  await nextTick()
  ideSubmenuElement.value?.querySelector<HTMLButtonElement>('.editor-menu-option, .editor-menu-refresh')?.focus()
}

function handleContextEscape() {
  if (ideSubmenuOpen.value) {
    ideSubmenuOpen.value = false
    firstMenuAction.value?.focus()
  } else {
    closeContextMenu()
  }
}

function handleOutsideClick(event: MouseEvent) {
  if (contextMenu.value && !contextMenuElement.value?.contains(event.target as Node)) {
    closeContextMenu()
  }
}

function handleKeydown(event: KeyboardEvent) {
  if (event.key === 'Escape') handleContextEscape()
}

onMounted(() => {
  window.addEventListener('click', handleOutsideClick)
  window.addEventListener('keydown', handleKeydown)
})

onBeforeUnmount(() => {
  window.removeEventListener('click', handleOutsideClick)
  window.removeEventListener('keydown', handleKeydown)
})
</script>

<template>
  <aside class="project-dock" :aria-label="t('dock.projects')">
    <nav class="project-list" :aria-label="t('dock.projects')">
      <button
        v-for="(project, index) in projects"
        :key="project.id"
        class="project-tile"
        :class="{
          active: project.id === selectedProjectId,
          pressed: project.id === pressedProjectId,
          dragging: project.id === draggingProjectId,
          'dragging-slot': project.id === draggingProjectId && dropPosition !== undefined,
          reorderable: projects.length > 1,
        }"
        :style="{ '--tile-color': project.iconColor || `hsl(${(index * 51 + 218) % 360} 38% 59%)`, '--tile-label-color': projectLabelForeground(project.iconColor || `hsl(${(index * 51 + 218) % 360} 38% 59%)`), ...tileStyle(project.id, index) }"
        type="button"
        :data-project-id="project.id"
        :aria-label="project.name"
        :aria-current="project.id === selectedProjectId ? 'page' : undefined"
        :title="`${project.name} · ${project.path}`"
        @pointerdown="startDrag($event, project.id)"
        @pointermove="moveDrag"
        @pointerup="endDrag"
        @pointercancel="cancelDrag"
        @click="selectProject($event, project.id)"
        @contextmenu.prevent.stop="openContextMenu($event, project.id)"
      >
        <img v-if="project.iconDataUrl" class="project-tile-image" :src="project.iconDataUrl" alt="" />
        <span v-else class="project-tile-label">
          <span v-for="(line, lineIndex) in splitProjectLabelLines(formatProjectLabel(project.initials || project.name))" :key="lineIndex" class="project-tile-label-line" :style="projectLabelLineStyle(line)">{{ line }}</span>
        </span>
        <span v-if="runningProjectIds.includes(project.id)" class="project-dot" />
      </button>
    </nav>
    <div
      v-if="contextMenu"
      ref="contextMenuElement"
      class="project-context-menu"
      role="menu"
      :aria-label="t('dock.projectMenu', { name: projects.find((project) => project.id === contextMenu?.projectId)?.name ?? '' })"
      :style="{ left: contextMenu.x + 'px', top: contextMenu.y + 'px' }"
      @click.stop
      @keydown.esc.stop.prevent="handleContextEscape"
    >
      <div class="project-context-submenu-anchor" :class="{ 'opens-left': submenuOpensLeft }" @mouseleave="ideSubmenuOpen = false">
        <button
          ref="firstMenuAction"
          class="project-context-submenu-trigger"
          type="button"
          role="menuitem"
          aria-haspopup="menu"
          :aria-expanded="ideSubmenuOpen"
          @mouseenter="ideSubmenuOpen = true"
          @click="ideSubmenuOpen = true"
          @keydown.right.prevent="openIdeSubmenu"
        >
          <Code2 :size="15" />{{ t('dock.openInIde') }}<ChevronRight class="context-submenu-arrow" :size="14" />
        </button>
        <div v-if="ideSubmenuOpen" ref="ideSubmenuElement" class="project-context-submenu" role="menu" :aria-label="t('dock.chooseIde')" @click.stop @keydown.left.stop.prevent="handleContextEscape">
          <p v-if="editorScanState === 'loading'" class="editor-menu-message" role="status">{{ t('dock.detectingIde') }}</p>
          <p v-else-if="editorScanState === 'failed'" class="editor-menu-message editor-menu-error" role="alert">{{ t('dock.detectFailed', { error: editorScanError }) }}</p>
          <p v-else-if="installedEditors.length === 0" class="editor-menu-message">{{ t('dock.noIde') }}</p>
          <button v-for="editor in installedEditors" v-else :key="editor.id" type="button" role="menuitem" class="editor-menu-option" @click="openProjectInEditor(editor.id)">
            <img class="editor-menu-icon" :src="editorIcons[editor.id]" alt="" aria-hidden="true" />
            {{ editor.name }}
          </button>
          <div class="editor-menu-divider" role="separator" />
          <button class="editor-menu-refresh" type="button" role="menuitem" :disabled="editorScanState === 'loading'" @click="scanInstalledEditors()">
            <RefreshCw :size="13" :class="{ spinning: editorScanState === 'loading' }" />{{ t('dock.rescan') }}
          </button>
        </div>
      </div>
      <div class="project-context-divider" role="separator" />
      <button type="button" role="menuitem" @click="emit('editProject', contextMenu.projectId); closeContextMenu()">
        <Pencil :size="15" />{{ t('dock.editProject') }}
      </button>
      <button class="danger" type="button" role="menuitem" @click="emit('deleteProject', contextMenu.projectId); closeContextMenu()">
        <Trash2 :size="15" />{{ t('dock.deleteProject') }}
      </button>
    </div>
    <button class="dock-action" type="button" :title="t('dock.addProject')" :aria-label="t('dock.addProject')" @click="emit('addProject')">
      <FolderPlus :size="18" />
    </button>
    <button class="dock-action" type="button" :title="t('dock.settings')" :aria-label="t('dock.settings')" @click="emit('openSettings')">
      <Settings2 :size="18" />
    </button>
    <button
      class="dock-action dock-collapse"
      type="button"
      :title="t('dock.compactMode')"
      :aria-label="t('dock.compactMode')"
      @click="emit('compact')"
    >
      <PanelLeftClose :size="18" />
    </button>
  </aside>
</template>
