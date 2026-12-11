<script setup lang="ts">
import { computed } from 'vue'
import { useI18n } from 'vue-i18n'
import { CircleAlert, CircleCheck, CirclePlay, CircleStop, Eraser, LoaderCircle, RotateCw, Square, TerminalSquare } from '@lucide/vue'
import ResourceUsageStatus from '@/components/ResourceUsageStatus.vue'
import type { SessionStatus } from '@/types/session'

const props = defineProps<{ status: SessionStatus; commandName?: string }>()
const emit = defineEmits<{ start: []; stop: []; reload: []; clear: [] }>()
const { t } = useI18n()
const statusLabel = computed(() => t(`toolbar.${props.status}`))
</script>

<template>
  <div class="command-toolbar">
    <div class="toolbar-buttons">
      <button class="toolbar-button start-button" type="button" :disabled="status === 'running' || status === 'starting' || status === 'stopping' || !commandName" @click="emit('start')">
        <CirclePlay class="action-icon-start" :size="16" />
        <span>{{ t('toolbar.start') }}</span>
      </button>
      <button class="toolbar-button" type="button" :disabled="status === 'stopped' || status === 'stopping'" @click="emit('stop')">
        <Square class="action-icon-stop" :size="15" />
        <span>{{ t('toolbar.stop') }}</span>
      </button>
      <button class="toolbar-button" type="button" :disabled="!commandName || status === 'starting' || status === 'stopping'" @click="emit('reload')">
        <RotateCw class="action-icon-reload" :size="16" />
        <span>{{ t('toolbar.reload') }}</span>
      </button>
      <button class="icon-button clear-logs" type="button" :title="t('toolbar.clear')" :aria-label="t('toolbar.clear')" @click="emit('clear')">
        <Eraser :size="16" />
      </button>
    </div>
    <div class="toolbar-status-group">
      <ResourceUsageStatus />
      <div class="session-state" :class="`state-${status}`" role="status">
        <CircleCheck v-if="status === 'running'" class="session-state-icon" :size="16" />
        <TerminalSquare v-else-if="status === 'ready'" class="session-state-icon" :size="16" />
        <LoaderCircle v-else-if="status === 'starting' || status === 'stopping'" class="session-state-icon spinning" :size="16" />
        <CircleAlert v-else-if="status === 'failed'" class="session-state-icon" :size="16" />
        <CircleStop v-else class="session-state-icon" :size="16" />
        <span>{{ statusLabel }}</span>
      </div>
    </div>
  </div>
</template>
