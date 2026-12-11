<script setup lang="ts">
import { useI18n } from 'vue-i18n'
import { X } from '@lucide/vue'
import { useEscapeClose } from '@/composables/useEscapeClose'

defineProps<{ closeToTray: boolean; configPath: string; locale: 'zh-CN' | 'en-US' }>()
const emit = defineEmits<{ updateCloseToTray: [enabled: boolean]; updateLocale: [locale: 'zh-CN' | 'en-US']; openConfig: []; close: [] }>()
const { t } = useI18n()
useEscapeClose(() => emit('close'))
</script>

<template>
  <div class="dialog-backdrop">
    <section class="dialog-card settings-dialog" role="dialog" aria-modal="true" :aria-label="t('settings.title')">
      <header class="dialog-header"><div><p class="eyebrow">{{ t('settings.eyebrow') }}</p><h2>{{ t('settings.title') }}</h2></div><button class="icon-button dialog-close-button" type="button" :aria-label="t('common.close')" :title="t('common.close')" @mousedown.stop @click.stop="emit('close')"><X :size="22" /></button></header>
      <label class="setting-row"><span><strong>{{ t('settings.language') }}</strong><small>{{ t('settings.languageHint') }}</small></span><select :value="locale" @change="emit('updateLocale', ($event.target as HTMLSelectElement).value as 'zh-CN' | 'en-US')"><option value="zh-CN">{{ t('settings.zhCN') }}</option><option value="en-US">{{ t('settings.enUS') }}</option></select></label>
      <label class="setting-row"><span><strong>{{ t('settings.closeToTray') }}</strong><small>{{ t('settings.closeToTrayHint') }}</small></span><input type="checkbox" :checked="closeToTray" @change="emit('updateCloseToTray', ($event.target as HTMLInputElement).checked)" /></label>
      <button class="secondary-button config-file-button" type="button" :aria-label="t('settings.openConfig')" :title="t('settings.openConfig')" :disabled="!configPath" @click="emit('openConfig')">
        <code>{{ configPath }}</code>
      </button>
    </section>
  </div>
</template>
