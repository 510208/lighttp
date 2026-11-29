<template>
  <!-- 回應面板 -->
  <div
    class="bg-lh-surface border-lh-surface-variant @container flex h-full min-h-0 flex-col gap-0"
    v-if="responseIsNormal === true && executionStatus !== 'cancelled'"
  >
    <div class="mt-4 flex items-center gap-2 px-10 md:px-6">
      <h2 class="text-lh-overlay-2 mr-4 text-sm font-bold text-nowrap">
        {{ $t("home.response_panel.title") }}
      </h2>
      <PanelBadge :variant="responseStatus" :icon="Dot">
        {{
          responseStore.status === undefined
            ? $t("home.response_panel.status.loading")
            : responseStore.status === null
              ? $t("home.response_panel.status.no_response")
              : responseStore.status
        }}
      </PanelBadge>

      <PanelBadge
        v-if="responseStore.size !== undefined"
        variant="ready"
        :icon="File"
      >
        {{ (responseStore.size / 1024).toFixed(2) }} KB
      </PanelBadge>

      <PanelBadge
        v-if="responseStore.timeTaken !== undefined"
        variant="ready"
        :icon="Timer"
      >
        {{ responseStore.timeTaken?.toFixed(3) }} ms
      </PanelBadge>
    </div>
    <Tabs default-value="body" class="flex min-h-0 flex-1 flex-col">
      <TabsList class="mt-2 gap-5 bg-transparent px-10 md:p-0 md:px-4">
        <TabsOptions
          value="body"
          name="Body"
          :chinese-name="$t('home.response_panel.tabs.body')"
        />
        <TabsOptions
          value="headers"
          name="Headers"
          :chinese-name="$t('home.response_panel.tabs.headers')"
        />
        <TabsOptions
          value="binary"
          name="Binary"
          :chinese-name="$t('home.response_panel.tabs.binary')"
        />
      </TabsList>
      <div
        id="setting-panel-content"
        class="mb-6 h-full min-h-0 overflow-hidden"
      >
        <TabsContent value="body" as-child><BodyPanel /></TabsContent>
        <TabsContent value="headers" as-child><HeaderTable /></TabsContent>
        <TabsContent value="binary" as-child><BinaryPanel /></TabsContent>
      </div>
    </Tabs>

    <ActionDropdown />
  </div>
  <WaitingResponse v-else-if="responseIsNormal === undefined" />
  <!-- 取消不是錯誤，優先於舊回應與錯誤畫面顯示。 -->
  <CancelledResponse v-else-if="executionStatus === 'cancelled'" />
  <ErrorResponse v-else :responseStoreBody="responseStore.body" />
</template>

<script setup lang="ts">
import { Tabs, TabsContent, TabsList } from "@/components/ui/tabs";
import TabsOptions from "@/components/common/TabsOption.vue";
import PanelBadge from "./common/PanelBadge.vue";
import BodyPanel from "./body/BodyPanel.vue";
import BinaryPanel from "./binary/BinaryPanel.vue";
import HeaderTable from "./header/HeaderTable.vue";
import WaitingResponse from "./WaitingResponseMessage.vue";
import CancelledResponse from "./CancelledResponse.vue";
import ErrorResponse from "./ErrorResponse.vue";

import { useResponseStore } from "@/stores/useResponseStore.ts";
import { useWorkspaceStore } from "@/stores/useWorkspaceStore.ts";
import { useExecutionStore } from "@/stores/useExecutionStore.ts";
import { computed } from "vue";

import { Dot, Timer, File } from "@lucide/vue";
import ActionDropdown from "@/components/Home/ResponsePanel/common/ActionDropdown.vue";

const responseStore = useResponseStore();
const workspace = useWorkspaceStore();
const executionStore = useExecutionStore();
const executionStatus = computed(
  () =>
    workspace.activeTabId &&
    executionStore.executions[workspace.activeTabId]?.status,
);
const responseStatus = computed(() => {
  if (responseStore.status === undefined) return "loading";
  if (responseStore.status === null) return "none";
  if (responseStore.status >= 400) return "error";
  return "success";
});

// Observe the response identity and error too, even when two tabs share a status.
const responseIsNormal = computed(() => {
  if (responseStore.status === undefined) return undefined;
  return !responseStore.error;
});
</script>

<style scoped></style>
