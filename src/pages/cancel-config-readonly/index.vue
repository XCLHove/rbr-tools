<script lang="ts" setup>
import RbrInstallPathText from '@/components/rbr-install-path-text/rbr-install-path-text.vue'
import { onMounted, ref } from 'vue'
import {
  cancelConfigReadonlyApi,
  disabledAutoCancelConfigReadonlyApi,
  enableAutoCancelConfigReadonlyApi,
  getConfigReadonlyApi,
  getIsEnableAutoCancelConfigReadonlyApi,
} from '@/invoke-apis/cancel-config-readonly.ts'
import { loadingStart } from '@/utils/LoadingUtils.ts'
import useRbrToolsStore from '@/stores/useRbrToolsStore.ts'
import { storeToRefs } from 'pinia'
import { ElMessage } from 'element-plus'
import PageReadme from '@/components/page-readme/page-readme.vue'
import ReadmeUrl from './README.md?url'
import PageHeader from '@/components/page-header/page-header.vue'
import { Refresh, Unlock } from '@element-plus/icons-vue'

const rbrToolsStore = useRbrToolsStore()
const { rbrInstallPath, rbrInstallPathValid } = storeToRefs(rbrToolsStore)
const configReadonly = ref<boolean | null>(null)
const configExists = ref<boolean | null>(null)

const isEnableAutoCancelConfigReadonly = ref(false)

function refreshIsEnableAutoCancelConfigReadonly() {
  const loadingEnd = loadingStart('加载状态...')
  getIsEnableAutoCancelConfigReadonlyApi()
    .then((v) => {
      isEnableAutoCancelConfigReadonly.value = v
    })
    .finally(() => loadingEnd())
}

async function refreshConfigReadonly() {
  if (!rbrInstallPathValid.value.valid) {
    ElMessage.error(rbrInstallPathValid.value.message)
    return
  }
  const loadingEnd = loadingStart('加载状态...')
  await getConfigReadonlyApi(rbrInstallPath.value)
    .then((v) => {
      configExists.value = v !== null
      configReadonly.value = v
    })
    .finally(() => loadingEnd())
}

async function switchAutoCancelConfigReadonly(enable: boolean) {
  if (!enable) {
    const loadingEnd = loadingStart('取消监听...')
    await disabledAutoCancelConfigReadonlyApi().finally(() => loadingEnd())
  } else {
    if (!rbrInstallPathValid.value.valid) {
      ElMessage.error(rbrInstallPathValid.value.message)
      return
    }
    if (!(await cancelConfigReadonly())) return
    const loadingEnd2 = loadingStart('开始监听...')
    await enableAutoCancelConfigReadonlyApi(rbrInstallPath.value).finally(() => loadingEnd2())
  }
  refreshIsEnableAutoCancelConfigReadonly()
}

async function cancelConfigReadonly() {
  if (!rbrInstallPathValid.value.valid) {
    ElMessage.error(rbrInstallPathValid.value.message)
    return false
  }
  if (configExists.value === false) {
    ElMessage.warning('未找到 RBR 配置文件，请先启动游戏并保存一次配置')
    return false
  }
  const loadingEnd = loadingStart('开始监听...')
  await cancelConfigReadonlyApi(rbrInstallPath.value).finally(() => loadingEnd())
  await refreshConfigReadonly()
  return true
}

onMounted(async () => {
  await rbrToolsStore.waitingLoad()
  refreshIsEnableAutoCancelConfigReadonly()
  refreshConfigReadonly()
})
</script>

<template>
  <div class="readonly-page page-stack w-full h-full">
    <page-header title="取消配置只读" description="监听配置文件状态，自动取消 RBR 写入的只读属性。" />
    <div class="toolbar">
      <rbr-install-path-text />
    </div>
    <el-descriptions class="settings-table" :column="1" border label-width="150">
      <el-descriptions-item label="配置文件状态">
        <div class="readonly-status">
          <el-tag v-if="configExists === false" size="large" type="warning">未找到配置文件</el-tag>
          <el-tag v-else-if="configReadonly === null" size="large" type="info">未知</el-tag>
          <el-tag v-else-if="configReadonly" size="large" type="danger">只读</el-tag>
          <el-tag v-else size="large" type="success">可写</el-tag>
          <div class="readonly-status__actions">
            <el-button type="primary" :icon="Refresh" @click="refreshConfigReadonly">刷新</el-button>
            <el-button type="success" :icon="Unlock" @click="cancelConfigReadonly">取消只读</el-button>
          </div>
        </div>
      </el-descriptions-item>
      <el-descriptions-item label="自动取消只读">
        <div class="readonly-auto">
          <el-switch
            :active-value="true"
            :inactive-value="false"
            :model-value="isEnableAutoCancelConfigReadonly"
            active-text="已开启"
            inactive-text="已关闭"
            inline-prompt
            @change="(v: any) => switchAutoCancelConfigReadonly(v as boolean)"
          ></el-switch>
          <span class="readonly-auto__hint">配置文件变为只读时自动取消只读状态</span>
        </div>
      </el-descriptions-item>
    </el-descriptions>
    <page-readme :url="ReadmeUrl" />
  </div>
</template>

<style lang="scss" scoped>
.readonly-status {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  gap: 10px;
}

.readonly-status__actions {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  gap: 8px;
  margin-left: auto;
}

.readonly-auto {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  gap: 12px;
}

.readonly-auto__hint {
  color: var(--app-text-secondary);
  font-size: 12px;
}
</style>
