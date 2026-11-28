<template>
  <div
    class="bg-lh-base absolute bottom-0 left-0 flex h-6 w-full items-center justify-between"
  >
    <!-- 左側 -->
    <div class="flex h-full items-center gap-0 text-sm">
      <StatusBadge
        :status="leftSideStatus.statProp"
        :icon="leftSideStatus.icon"
        :iconClass="leftSideStatus.iconClass"
      >
        {{ leftSideStatus.content }}
      </StatusBadge>

      <!-- 請求時間 -->
      <StatusBadge v-if="requestTime !== null" status="none" :icon="Timer">
        {{ requestTime.toFixed(3) }} ms
      </StatusBadge>

      <!-- Proxy狀態 -->
      <StatusBadge :status="proxyStatus.statProp" :icon="proxyStatus.icon">
        {{ proxyStatus.content }}
      </StatusBadge>
    </div>

    <!-- 右側 -->
    <div class="flex h-full items-center gap-0 text-sm">
      <StatusBadge status="none"> Lighttp v{{ appVersion }} </StatusBadge>
    </div>
  </div>
</template>

<script setup lang="ts">
import StatusBadge from "@/components/Home/StatusBar/StatusBadge.vue";
import { getVersion } from "@tauri-apps/api/app";
import {
  Ellipsis,
  CheckCircle,
  ServerOff,
  PcCase,
  Loader,
  LoaderCircle,
  Timer,
  Globe,
  GlobeOff,
  GlobeLock,
  Ban,
} from "@lucide/vue";

import { useResponseStore } from "@/stores/useResponseStore.ts";
import { useRequestStore } from "@/stores/useRequestStore.ts";
import { useWorkspaceStore } from "@/stores/useWorkspaceStore.ts";
import { useExecutionStore } from "@/stores/useExecutionStore.ts";
import { watch, ref, computed, onMounted } from "vue";
import { useI18n } from "vue-i18n";

const { t } = useI18n();

const requestStore = useRequestStore();
const responseStore = useResponseStore();
const workspace = useWorkspaceStore();
const executionStore = useExecutionStore();

// 目前分頁最近一次請求的執行狀態，用於顯示「已取消」。
const executionStatus = computed(() => {
  const execution = workspace.activeTabId
    ? executionStore.executions[workspace.activeTabId]
    : undefined;
  return execution?.status;
});

const requestTime = ref<number | null>(null);
const leftSideStatus = ref({
  statProp: "ready", // 預設為 ready
  icon: Ellipsis,
  iconClass: undefined,
  content: t("home.status_bar.left_side_status.ready"), // 預設顯示 Ready
} as {
  statProp:
    | "ready"
    | "error"
    | "errorText"
    | "success"
    | "successText"
    | "loading"
    | "loadingText"
    | "cancelled"
    | "none";
  icon?: any; // 圖標為lucide圖標組件
  iconClass?: string;
  content: string;
});
const proxyStatus = ref({
  statProp: "none",
  icon: Globe,
  content: t("home.status_bar.proxy_status.none"),
} as {
  statProp:
    | "ready"
    | "error"
    | "errorText"
    | "success"
    | "successText"
    | "loading"
    | "loadingText"
    | "none";
  icon?: any; // 圖標為lucide圖標組件
  content: string;
});
const appVersion = ref("");

onMounted(async () => {
  appVersion.value = await getVersion();
});

// 監視 responseStore 的 status 屬性與執行狀態，當它們改變時修改左側的狀態顯示
watch(
  [() => responseStore.status, executionStatus],
  ([newStatus, execution]) => {
    // 請求被取消時顯示「已取消」，不要顯示舊回應的狀態。
    if (execution === "cancelled") {
      leftSideStatus.value.statProp = "cancelled";
      leftSideStatus.value.content = t(
        "home.status_bar.left_side_status.cancelled",
      );
      leftSideStatus.value.icon = Ban;
      leftSideStatus.value.iconClass = undefined;
      return;
    }
    //#region status內為HTTP狀態碼，當為null時表示ready狀態
    if (newStatus === null) {
      // 當 status 是 "ready" 時，顯示 Ready
      leftSideStatus.value.statProp = "ready";
      leftSideStatus.value.content = t(
        "home.status_bar.left_side_status.ready",
      );
      leftSideStatus.value.icon = Ellipsis;
      leftSideStatus.value.iconClass = undefined;
    } else if (newStatus === undefined) {
      leftSideStatus.value.statProp = "loading";
      leftSideStatus.value.content = t(
        "home.status_bar.left_side_status.loading",
      );
      leftSideStatus.value.icon = LoaderCircle;
      leftSideStatus.value.iconClass = "animate-spin";
    } else if (newStatus >= 200 && newStatus < 300) {
      leftSideStatus.value.statProp = "success";
      leftSideStatus.value.content = t(
        "home.status_bar.left_side_status.success",
        { status: newStatus },
      );
      leftSideStatus.value.icon = CheckCircle;
      leftSideStatus.value.iconClass = undefined;
    } else if (newStatus >= 400 && newStatus < 500) {
      leftSideStatus.value.statProp = "error";
      leftSideStatus.value.content = t(
        "home.status_bar.left_side_status.error_client",
        { status: newStatus },
      );
      leftSideStatus.value.icon = PcCase;
      leftSideStatus.value.iconClass = undefined;
    } else if (newStatus >= 500 && newStatus < 600) {
      leftSideStatus.value.statProp = "error";
      leftSideStatus.value.content = t(
        "home.status_bar.left_side_status.error_server",
        { status: newStatus },
      );
      leftSideStatus.value.icon = ServerOff;
      leftSideStatus.value.iconClass = undefined;
    } else {
      // 其他狀態顯示 None
      leftSideStatus.value.statProp = "none";
      leftSideStatus.value.content = t("home.status_bar.left_side_status.none");
      leftSideStatus.value.icon = Loader;
      leftSideStatus.value.iconClass = "animate-spin";
    }
    //#endregion
  },
  { immediate: true },
);

// 監視 responseStore 的 requestTime 屬性，當它改變時更新 requestTime 變數
watch(
  () => responseStore.timeTaken,
  (newRequestTime) => {
    requestTime.value = newRequestTime;
  },
  { immediate: true },
);

function checkProxyStatus() {
  if (requestStore.proxyConfig.enabled) {
    if (
      requestStore.proxyConfig.host != "" &&
      requestStore.proxyConfig.port != 0
    ) {
      proxyStatus.value.statProp = "successText";
      proxyStatus.value.content = t(
        "home.status_bar.proxy_status.success_text",
      );
      proxyStatus.value.icon = GlobeLock;
    } else {
      proxyStatus.value.statProp = "loadingText";
      proxyStatus.value.content = t(
        "home.status_bar.proxy_status.loading_text",
      );
      proxyStatus.value.icon = GlobeOff;
    }
  } else {
    proxyStatus.value.statProp = "none";
    proxyStatus.value.content = t("home.status_bar.proxy_status.none");
    proxyStatus.value.icon = Globe;
  }
}

watch(
  () => requestStore.proxyConfig,
  () => {
    checkProxyStatus();
  },
  { deep: true, immediate: true },
);
</script>

<style scoped></style>
