<script setup lang="ts">
import { useI18n } from 'vue-i18n'
import { FilePenLine, Plus, TerminalSquare, X } from '@lucide/vue'
import type { CommandPreset } from '@/types/project'
import type { SessionStatus } from '@/types/session'

defineProps<{
  commands: CommandPreset[]
  selectedCommandId?: string
  statuses: Record<string, SessionStatus>
}>()
const emit = defineEmits<{
  select: [commandId: string]
  add: []
  edit: []
  remove: [commandId: string]
}>()
const { t } = useI18n()
</script>

<template>
  <section class="command-tabs" :aria-label="t('tabs.projectCommands')">
    <div class="tab-strip" role="tablist">
      <div
        v-for="command in commands"
        :key="command.id"
        role="presentation"
        class="command-tab-shell"
        :class="{ selected: command.id === selectedCommandId }"
      >
        <button
          class="command-tab"
          type="button"
          role="tab"
          :aria-selected="command.id === selectedCommandId"
          @click="emit('select', command.id)"
        >
          <span class="tab-terminal" :class="{ live: statuses[command.id] === 'running' }">
            <TerminalSquare :size="15" />
          </span>
          <span class="tab-name">{{ command.name }}</span>
          <span v-if="statuses[command.id] === 'running'" class="tab-live-dot" />
        </button>
        <button class="command-tab-close" type="button" :aria-label="t('tabs.deleteCommand', { name: command.name })" :title="t('tabs.deleteNamed', { name: command.name })" @click="emit('remove', command.id)">
          <X :size="17" />
        </button>
      </div>
    </div>
    <div class="tab-actions">
      <button class="icon-button tab-edit" type="button" :title="t('tabs.editCommand')" :aria-label="t('tabs.editCommand')" :disabled="!selectedCommandId" @click="emit('edit')">
        <FilePenLine :size="17" />
      </button>
      <button class="icon-button add-command" type="button" :title="t('tabs.addCommand')" :aria-label="t('tabs.addCommand')" @click="emit('add')">
        <Plus :size="18" />
      </button>
    </div>
  </section>
</template>
