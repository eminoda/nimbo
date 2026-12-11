<script setup lang="ts">
import { onBeforeUnmount, onMounted, shallowRef } from 'vue'
import { useI18n } from 'vue-i18n'
import { nimboApi } from '@/services/tauri'
import type { AppResourceUsage } from '@/types/metrics'

const refreshIntervalMs = 5000
const usage = shallowRef<AppResourceUsage>({ cpuPercent: null, memoryBytes: null })
const { t } = useI18n()
let timer: number | undefined
let requestPending = false

async function refreshUsage() {
  if (requestPending) return
  requestPending = true
  try {
    usage.value = await nimboApi.getAppResourceUsage()
  } catch {
    if (usage.value.cpuPercent === null && usage.value.memoryBytes === null) {
      usage.value = { cpuPercent: null, memoryBytes: null }
    }
  } finally {
    requestPending = false
  }
}

function formatCpu(value: number | null) {
  return value === null ? '—' : `${value.toFixed(1)}%`
}

function formatMemory(value: number | null) {
  return value === null ? '—' : `${(value / 1024 / 1024).toFixed(1)} MB`
}

onMounted(() => {
  void refreshUsage()
  timer = window.setInterval(() => void refreshUsage(), refreshIntervalMs)
})

onBeforeUnmount(() => {
  if (timer !== undefined) window.clearInterval(timer)
})
</script>

<template>
  <div class="resource-usage-status" :aria-label="t('resource.label')">
    <span :title="t('resource.cpuTitle', { value: formatCpu(usage.cpuPercent) })">CPU {{ formatCpu(usage.cpuPercent) }}</span>
    <span class="resource-usage-divider" aria-hidden="true">·</span>
    <span :title="t('resource.memoryTitle', { value: formatMemory(usage.memoryBytes) })">MEM {{ formatMemory(usage.memoryBytes) }}</span>
  </div>
</template>
