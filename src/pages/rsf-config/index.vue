<script setup lang="ts">
import RbrInstallPathText from '@/components/rbr-install-path-text/rbr-install-path-text.vue'
import { onMounted, ref } from 'vue'
import useRbrToolsStore from '@/stores/useRbrToolsStore.ts'
import { storeToRefs } from 'pinia'
import { ElMessage } from 'element-plus'
import { loadingStart } from '@/utils/LoadingUtils.ts'
import { parse, stringify } from 'ini'
import { checkRsfInstallStatusApi, readRsfConfigApi, writeRsfConfigApi } from '@/invoke-apis/rsf-config.ts'
import { simpleClone } from '@/utils/simpleClone.ts'
import { CircleCheck, Refresh, RefreshLeft } from '@element-plus/icons-vue'
import PageReadme from '@/components/page-readme/page-readme.vue'
import ReadmeUrl from './README.md?url'
import PageHeader from '@/components/page-header/page-header.vue'

const rbrToolsStore = useRbrToolsStore()
const { rbrInstallPath, rbrInstallPathValid } = storeToRefs(rbrToolsStore)

const rsfConfig = ref(getDefaultRsfConfig())
const rsfInstallStatus = ref<'已安装' | '未安装' | '未知'>('未知')

function getDefaultRsfConfig() {
  return {
    drive: {
      show_advanced_options: false,
    },
  }
}

async function checkRsfInstallStatus() {
  const loadingEnd = loadingStart('获取 RSF 安装状态...')
  await checkRsfInstallStatusApi(rbrInstallPath.value)
    .then((r) => {
      rsfInstallStatus.value = r as any
      if (rsfInstallStatus.value !== '已安装') {
        rsfConfig.value = getDefaultRsfConfig()
      }
    })
    .finally(() => loadingEnd())
}

async function refreshRsfConfig(options?: { showMessage?: boolean }) {
  if (!rbrInstallPathValid.value.valid) {
    ElMessage.error(rbrInstallPathValid.value.message)
    return
  }
  await checkRsfInstallStatus()
  // 未安装 RSF 时没有可读取的配置，展示未安装状态而不是报错
  if (rsfInstallStatus.value !== '已安装') {
    if (options?.showMessage) {
      ElMessage.warning('RSF 未安装，请先安装 RSF！')
    }
    return
  }
  const loadingEnd = loadingStart('读取 RSF 配置...')
  readRsfConfigApi(rbrInstallPath.value)
    .then((iniText) => {
      const config = parse(iniText)
      rsfConfig.value = Object.assign(getDefaultRsfConfig(), config)
      if (options?.showMessage) {
        ElMessage.success('配置读取成功！')
      }
    })
    .finally(() => loadingEnd())
}

function saveRsfConfig() {
  if (rsfInstallStatus.value !== '已安装') {
    ElMessage.warning('RSF 未安装，请先安装 RSF！')
    return
  }
  const iniText = stringify(rsfConfig.value, {
    whitespace: true,
  })
  const loadingEnd = loadingStart('保存 RBR 配置...')
  writeRsfConfigApi(rbrInstallPath.value, iniText)
    .then(() => {
      ElMessage.success('保存完毕！')
      refreshRsfConfig()
    })
    .finally(() => loadingEnd())
}

function resetRsfConfig() {
  rsfConfig.value = Object.assign(simpleClone(rsfConfig.value), getDefaultRsfConfig())
  ElMessage.success('已重置为默认配置，请自行保存！')
}

onMounted(async () => {
  await rbrToolsStore.waitingLoad()
  await refreshRsfConfig().catch(() => {})
})
</script>

<template>
  <div class="page-stack rsf-config-page">
    <page-header title="RSF 配置" description="调整 RSF 插件的显示选项。" />
    <div class="toolbar">
      <rbr-install-path-text />
      <el-tag :type="!rbrInstallPathValid.valid ? 'danger' : rsfInstallStatus === '已安装' ? 'success' : 'warning'" class="text-nowrap" size="large">
        {{ !rbrInstallPathValid.valid ? rbrInstallPathValid.message : rsfInstallStatus }}
      </el-tag>
      <div class="toolbar__actions">
        <el-button type="primary" :icon="Refresh" @click="refreshRsfConfig({ showMessage: true })">刷新配置</el-button>
        <el-button type="success" :icon="CircleCheck" @click="saveRsfConfig">保存配置</el-button>
        <el-button type="warning" :icon="RefreshLeft" @click="resetRsfConfig">默认配置</el-button>
      </div>
    </div>
    <el-descriptions class="settings-table" :column="1" border label-width="150">
      <el-descriptions-item label="显示高级选项">
        <el-switch active-text="已开启" inactive-text="已关闭" inline-prompt v-model="rsfConfig.drive.show_advanced_options"></el-switch>
      </el-descriptions-item>
    </el-descriptions>
    <page-readme :url="ReadmeUrl" />
  </div>
</template>

<style scoped lang="scss"></style>
