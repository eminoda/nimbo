<script setup lang="ts">
import { onMounted, shallowRef, watch } from 'vue'
import { useI18n } from 'vue-i18n'
import { RefreshCw, X } from '@lucide/vue'
import { nimboApi } from '@/services/tauri'
import { localizeError } from '@/i18n/errors'
import { useEscapeClose } from '@/composables/useEscapeClose'
import type { CommandPreset, PackageScript } from '@/types/project'

const props = defineProps<{ command?: CommandPreset; projectId: string; projectPath: string }>()
const emit = defineEmits<{ save: [command: CommandPreset]; cancel: [] }>()
const { t } = useI18n()
useEscapeClose(() => emit('cancel'))
const name = shallowRef(props.command?.name ?? '')
const commandLine = shallowRef(props.command?.commandLine ?? '')
const cwd = shallowRef(props.command?.cwd ?? '')
const autoStart = shallowRef(props.command?.autoStart ?? false)
const envText = shallowRef(Object.entries(props.command?.env ?? {}).map(([key, value]) => `${key}=${value}`).join('\n'))
const error = shallowRef('')
const packageScripts = shallowRef<PackageScript[]>([])
const packageManager = shallowRef('')
const selectedScriptName = shallowRef('')
const scriptsLoading = shallowRef(false)
const scriptsError = shallowRef('')

onMounted(() => { void loadPackageScripts() })

async function loadPackageScripts() {
  scriptsLoading.value = true
  scriptsError.value = ''
  try {
    const result = await nimboApi.listPackageScripts(props.projectId)
    packageManager.value = result.packageManager
    packageScripts.value = result.scripts
  } catch (cause) {
    packageScripts.value = []
    scriptsError.value = localizeError(cause)
  } finally {
    scriptsLoading.value = false
  }
}

function applySelectedScript() {
  const selected = packageScripts.value.find((script) => script.name === selectedScriptName.value)
  if (!selected) return
  name.value = selected.name
  commandLine.value = selected.commandLine
  error.value = ''
}

function markManualCommand() {
  selectedScriptName.value = ''
}

watch(() => props.command, (command) => {
  name.value = command?.name ?? ''
  commandLine.value = command?.commandLine ?? ''
  cwd.value = command?.cwd ?? ''
  autoStart.value = command?.autoStart ?? false
  envText.value = Object.entries(command?.env ?? {}).map(([key, value]) => `${key}=${value}`).join('\n')
  selectedScriptName.value = ''
})

function save() {
  if (!name.value.trim()) { error.value = t('commandEditor.enterName'); return }
  if (!commandLine.value.trim()) { error.value = t('commandEditor.enterCommand'); return }
  const env: Record<string, string> = {}
  for (const row of envText.value.split(/\r?\n/).filter(Boolean)) {
    const separator = row.indexOf('=')
    if (separator < 1) { error.value = t('commandEditor.invalidEnv', { row }); return }
    env[row.slice(0, separator).trim()] = row.slice(separator + 1)
  }
  emit('save', {
    id: props.command?.id ?? crypto.randomUUID(),
    name: name.value.trim(),
    commandLine: commandLine.value.trim(),
    cwd: cwd.value.trim() || undefined,
    env,
    kind: props.command?.kind ?? 'service',
    autoStart: autoStart.value,
  })
}
</script>

<template>
  <div class="dialog-backdrop">
    <form class="dialog-card command-dialog" role="dialog" aria-modal="true" :aria-label="command ? t('commandEditor.editTitle') : t('commandEditor.addTitle')" @submit.prevent="save">
      <header class="dialog-header"><div><p class="eyebrow">{{ t('common.command') }}</p><h2>{{ command ? t('commandEditor.editTitle') : t('commandEditor.addTitle') }}</h2></div><button class="icon-button dialog-close-button" type="button" :aria-label="t('common.close')" :title="t('common.close')" @mousedown.stop @click.stop="emit('cancel')"><X :size="22" /></button></header>
      <section class="script-picker" :aria-label="t('commandEditor.scripts')">
        <div class="script-picker-heading">
          <span><strong>{{ t('commandEditor.pickScript') }}</strong><small v-if="packageManager">{{ packageManager }}</small></span>
          <button class="script-refresh" type="button" :disabled="scriptsLoading" :title="t('commandEditor.rescanScripts')" @click="loadPackageScripts">
            <RefreshCw :size="14" :class="{ spinning: scriptsLoading }" />{{ t('common.refresh') }}
          </button>
        </div>
        <label class="field-label script-select-label">
          <select v-model="selectedScriptName" :disabled="scriptsLoading || packageScripts.length === 0" @change="applySelectedScript">
            <option value="">{{ scriptsLoading ? t('common.loading') : packageScripts.length ? t('commandEditor.selectScript') : t('commandEditor.noScripts') }}</option>
            <option v-for="script in packageScripts" :key="script.name" :value="script.name">{{ script.name }}</option>
          </select>
        </label>
        <p v-if="selectedScriptName" class="script-source">{{ packageScripts.find((script) => script.name === selectedScriptName)?.script }}</p>
        <p v-else-if="scriptsError" class="script-hint">{{ scriptsError }}</p>
        <p v-else-if="!scriptsLoading && packageScripts.length === 0" class="script-hint">{{ t('commandEditor.manualHint') }}</p>
      </section>
      <label class="field-label">{{ t('commandEditor.name') }}<input v-model="name" autofocus maxlength="48" :placeholder="t('commandEditor.namePlaceholder')" /></label>
      <label class="field-label">{{ t('commandEditor.line') }}<input v-model="commandLine" :placeholder="t('commandEditor.linePlaceholder')" autocomplete="off" @input="markManualCommand" /></label>
      <details class="advanced-fields"><summary>{{ t('commandEditor.advanced') }}</summary>
        <label class="field-label">{{ t('commandEditor.cwd') }} <span class="field-note">{{ t('commandEditor.cwdDefault') }}</span><input v-model="cwd" :placeholder="projectPath" /></label>
        <label class="field-label">{{ t('commandEditor.env') }} <span class="field-note">{{ t('commandEditor.envHint') }}</span><textarea v-model="envText" rows="3" placeholder="PORT=3000"></textarea></label>
      </details>
      <p v-if="error" class="form-error" role="alert">{{ error }}</p>
      <footer class="dialog-actions"><button class="secondary-button" type="button" @click="emit('cancel')">{{ t('common.cancel') }}</button><button class="primary-button" type="submit">{{ t('commandEditor.save') }}</button></footer>
    </form>
  </div>
</template>
