<template>
  <div class="flex h-full flex-col border-t">
    <div
      class="flex h-full w-full flex-col items-center justify-center gap-4 bg-zinc-900"
    >
      <IconContainer><LoaderCircle class="animate-spin" /></IconContainer>
      <div class="flex flex-col items-center justify-center gap-0">
        <h2 class="text-lg font-semibold text-white">
          {{ $t("home.response_panel.waiting_response.title") }}
        </h2>
        <p class="text-lh-overlay-2 text-sm">
          {{ $t("home.response_panel.waiting_response.description") }}
        </p>
      </div>
      <Button
        variant="outline"
        size="sm"
        class="cursor-pointer"
        @click="cancelRequest"
      >
        <X />
        {{ $t("home.response_panel.waiting_response.cancel_button") }}
      </Button>
    </div>
  </div>
</template>

<script setup lang="ts">
import IconContainer from "@/components/ui/icon-ct/IconContainer.vue";
import { Button } from "@/components/ui/button";
import { LoaderCircle, X } from "@lucide/vue";
import { useWorkspaceStore } from "@/stores/useWorkspaceStore";
import { useExecutionStore } from "@/stores/useExecutionStore";

const workspace = useWorkspaceStore();
const executionStore = useExecutionStore();

function cancelRequest() {
  const tabId = workspace.activeTabId;
  // 此畫面只會在請求進行中顯示，直接取消目前分頁的執行。
  if (tabId) executionStore.cancelTabExecutions(tabId);
}
</script>

<style scoped></style>
