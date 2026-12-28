<script lang="ts" setup>
import { computed, nextTick, onMounted, ref, watch } from 'vue'
import { storeToRefs } from 'pinia'
import { ElMessage, type TableInstance } from 'element-plus'
import { Download, Refresh } from '@element-plus/icons-vue'
import { fetch as tauriFetch } from '@tauri-apps/plugin-http'
import useRbrToolsStore from '@/stores/useRbrToolsStore.ts'
import RbrInstallPathText from '@/components/rbr-install-path-text/rbr-install-path-text.vue'
import { loadingStart } from '@/utils/LoadingUtils.ts'
import { log_error, log_warn } from '@/invoke-apis/file-log.ts'
import { listRsfLauncherLanguagesFilesApi, writeRsfLauncherLanguagesFileApi } from '@/invoke-apis/rsf-launcher-languages-installer.ts'
import type { LanguageFile, LanguageSource } from './type.ts'
import PageHeader from '@/components/page-header/page-header.vue'

const rbrToolsStore = useRbrToolsStore()
const { rbrInstallPath, rbrInstallPathValid } = storeToRefs(rbrToolsStore)

const languageSources = ref<LanguageSource[]>([])
const currentSourceName = ref('')
const currentSource = computed<LanguageSource | null>(
  () => languageSources.value.find((source) => source.sourceName === currentSourceName.value) || languageSources.value[0] || null,
)
const currentFileList = computed(() => currentSource.value?.fileList || [])
const installedFileList = ref<string[]>([])
const selectedRows = ref<LanguageFile[]>([])
const tableRef = ref<TableInstance>()

watch(currentSourceName, () => {
  selectedRows.value = []
  nextTick(() => tableRef.value?.clearSelection())
})

function isInstalled(fileName: string) {
  return installedFileList.value.includes(fileName)
}

function onSelectionChange(rows: LanguageFile[]) {
  selectedRows.value = rows
}

async function getRsfLauncherLanguagesFromGiteeApi() {
  const res = await tauriFetch(`https://gitee.com/xclhove/rbr-tools/releases/download/rsf-launcher-languages/languages.json?_t=${Date.now()}`, {
    method: 'GET',
    headers: {
      'Content-Type': 'application/json',
    },
    connectTimeout: 5 * 1000,
  })
  if (!res.ok) {
    throw new Error(`HTTP ${res.status} ${res.statusText}`)
  }
  return res.json() as Promise<Record<any, any>>
}

async function getRsfLauncherLanguagesFromGithubApi() {
  const res = await tauriFetch(`https://github.com/XCLHove/rbr-tools/releases/download/rsf-launcher-languages/languages.json?_t=${Date.now()}`, {
    method: 'GET',
    headers: {
      'Content-Type': 'application/json',
    },
    connectTimeout: 5 * 1000,
  })
  if (!res.ok) {
    throw new Error(`HTTP ${res.status} ${res.statusText}`)
  }
  return res.json() as Promise<Record<any, any>>
}

async function getRsfLauncherLanguagesApi() {
  try {
    return await getRsfLauncherLanguagesFromGiteeApi()
  } catch (e: any) {
    log_warn(`getRsfLauncherLanguagesApi: ${e?.message || e}`)
  }
  return await getRsfLauncherLanguagesFromGithubApi()
}

async function getLanguages() {
  const loadingEnd = loadingStart('获取语言列表...')
  try {
    const data = (await getRsfLauncherLanguagesApi()) as { languages?: LanguageSource[] }
    languageSources.value = data.languages || []
    if (!languageSources.value.some((source) => source.sourceName === currentSourceName.value)) {
      currentSourceName.value = languageSources.value[0]?.sourceName || ''
    }
  } catch (e: any) {
    const errMsg = e?.message || e?.toString()
    log_error(`getRsfLauncherLanguages: ${errMsg}`)
    ElMessage.error(`获取语言列表出错：${errMsg}`)
  } finally {
    loadingEnd()
  }
}

async function refreshInstalledFiles() {
  if (!rbrInstallPathValid.value.valid) {
    installedFileList.value = []
    return
  }
  await listRsfLauncherLanguagesFilesApi(rbrInstallPath.value)
    .then((files) => {
      installedFileList.value = files
    })
    .catch(() => {
      installedFileList.value = []
    })
}

async function downloadLanguageFile(source: LanguageSource, file: LanguageFile) {
  const url = `${source.baseUrl}/${file.file}`
  const res = await tauriFetch(url, {
    method: 'GET',
    connectTimeout: 15 * 1000,
  })
  if (!res.ok) {
    throw new Error(`HTTP ${res.status} ${res.statusText}`)
  }
  const content = await res.text()
  await writeRsfLauncherLanguagesFileApi(rbrInstallPath.value, file.file, content)
}

async function installLanguage(file: LanguageFile) {
  if (!rbrInstallPathValid.value.valid) {
    ElMessage.error('请前往配置界面配置正确的 RBR 安装目录！')
    return
  }
  const source = currentSource.value
  if (!source) return

  const loadingEnd = loadingStart(`正在安装 ${file.name}...`)
  try {
    await downloadLanguageFile(source, file)
    await refreshInstalledFiles()
    ElMessage.success(`${file.name} 安装成功！`)
  } catch (e: any) {
    const errMsg = e?.message || e?.toString()
    log_error(`installRsfLauncherLanguage(${file.file}): ${errMsg}`)
    ElMessage.error(`安装失败：${errMsg}`)
  } finally {
    loadingEnd()
  }
}

async function batchInstall() {
  if (!rbrInstallPathValid.value.valid) {
    ElMessage.error('请前往配置界面配置正确的 RBR 安装目录！')
    return
  }
  const source = currentSource.value
  if (!source) return
  const files = [...selectedRows.value]
  if (files.length === 0) {
    ElMessage.warning('请先选择要安装的语言！')
    return
  }

  const loadingEnd = loadingStart('正在批量安装...')
  let successCount = 0
  let failedCount = 0
  try {
    for (const file of files) {
      try {
        await downloadLanguageFile(source, file)
        successCount += 1
      } catch (e: any) {
        failedCount += 1
        const errMsg = e?.message || e?.toString()
        log_error(`batchInstallRsfLauncherLanguage(${file.file}): ${errMsg}`)
      }
    }
    await refreshInstalledFiles()
    if (failedCount === 0) {
      ElMessage.success(`批量安装成功，共安装 ${successCount} 个语言！`)
    } else {
      ElMessage.warning(`批量安装完成：成功 ${successCount} 个，失败 ${failedCount} 个`)
    }
  } finally {
    loadingEnd()
  }
}

async function refresh() {
  await getLanguages()
  await refreshInstalledFiles()
}

onMounted(async () => {
  await rbrToolsStore.waitingLoad()
  await refresh()
})
</script>

<template>
  <div class="home-page page-stack w-full h-full">
    <page-header title="RSFLauncher 多语言安装" description="获取可用的语言包，安装或更新到 RBR 游戏目录。" />
    <div class="toolbar">
      <rbr-install-path-text />
      <div class="toolbar__actions">
        <el-button :icon="Refresh" type="primary" @click="refresh">重新获取语言列表</el-button>
        <el-button :icon="Download" type="primary" :disabled="selectedRows.length === 0" @click="batchInstall">
          批量安装{{ selectedRows.length ? `(${selectedRows.length})` : '' }}
        </el-button>
      </div>
    </div>
    <el-tabs v-model="currentSourceName" class="source-tabs">
      <el-tab-pane v-for="source in languageSources" :key="source.sourceName" :label="source.sourceName" :name="source.sourceName" />
    </el-tabs>
    <el-table ref="tableRef" :data="currentFileList" border class="language-table" show-overflow-tooltip @selection-change="onSelectionChange">
      <el-table-column align="center" type="selection" width="55" />
      <el-table-column label="语言名称" prop="name"></el-table-column>
      <el-table-column label="文件名" prop="file"></el-table-column>
      <el-table-column align="center" fixed="right" label="操作" width="100">
        <template #default="{ row }">
          <div class="flex justify-center">
            <el-button type="primary" @click="installLanguage(row)">{{ isInstalled(row.file) ? '更新' : '安装' }}</el-button>
          </div>
        </template>
      </el-table-column>
    </el-table>
  </div>
</template>

<style lang="scss" scoped>
.source-tabs {
  flex: none;

  :deep(.el-tabs__header) {
    margin-bottom: 0;
  }
}
</style>
