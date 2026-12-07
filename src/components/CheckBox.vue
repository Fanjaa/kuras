<script setup lang="ts">
import { Check } from "lucide-vue-next";

defineProps<{
  checked: boolean;
  disabled?: boolean;
}>();

defineEmits<{
  toggle: [];
}>();
</script>

<template>
  <button
    type="button"
    role="checkbox"
    :aria-checked="checked"
    :disabled="disabled"
    @click.stop="$emit('toggle')"
    class="w-[15px] h-[15px] rounded-[4px] flex items-center justify-center transition-colors duration-100 shrink-0"
    :class="[
      disabled
        ? 'opacity-40 cursor-not-allowed bg-[var(--surface-active)] border border-[var(--border)]'
        : checked
          ? 'bg-[var(--accent)] border border-[var(--accent)] text-white cursor-pointer'
          : 'bg-transparent border border-[var(--border-strong)] hover:border-[var(--text-muted)] cursor-pointer',
    ]"
  >
    <Check v-if="checked" class="w-3 h-3 stroke-[2.75]" />
  </button>
</template>
