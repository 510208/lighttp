<template>
  <div class="flex h-full flex-col items-center justify-center gap-4 border-t">
    <IconContainer>
      <Ban class="text-lh-yellow" />
    </IconContainer>
    <div class="flex flex-col items-center justify-center gap-0">
      <h2 class="text-lg font-semibold text-white">
        {{ $t("home.response_panel.cancelled_response.title") }}
      </h2>
      <p class="text-lh-overlay-2 text-sm">
        {{ $t("home.response_panel.cancelled_response.description") }}
      </p>
    </div>
  </div>
</template>

<script setup lang="ts">
import IconContainer from "@/components/ui/icon-ct/IconContainer.vue";
import { Ban } from "@lucide/vue";
</script>

<style scoped></style>
