<script lang="ts" setup>
import { computed, onMounted, ref } from 'vue'
import { getVersion } from '@tauri-apps/api/app'
import { check } from '@tauri-apps/plugin-updater'
import { ElMessage, ElMessageBox } from 'element-plus'
import { log_error } from '@/invoke-apis/file-log.ts'
import axios from 'axios'
import { GithubReleaseInfo } from '@/pages/update/type.ts'
import MarkdownPreview from '@/components/markdown-preview/markdown-preview.vue'
import { writeText } from '@tauri-apps/plugin-clipboard-manager'
import { useLoading } from '@/utils/LoadingUtils.ts'
import { decodeMulti } from '@/utils/base64Utils.ts'
import { Download, Refresh } from '@element-plus/icons-vue'
import PageHeader from '@/components/page-header/page-header.vue'

const currentVersion = ref('')
const latestVersion = ref('')
const downloading = ref(false)
const totalDownloadSize = ref(0)
const currentDownLoadSize = ref(0)
const updateAvailable = computed(() => latestVersion.value && latestVersion.value !== currentVersion.value)
const downloadPercentage = computed(() => {
  if (currentDownLoadSize.value === 0) return 0
  return Math.ceil((currentDownLoadSize.value / totalDownloadSize.value) * 100)
})
const checkTimeout = 3 * 1000
const { loadingStart, loading, loadingText } = useLoading()
const downloadLinkList = ref([
  { name: 'gitee', url: 'https://gitee.com/xclhove/rbr-tools/releases/latest' },
  { name: 'github', url: 'https://github.com/xclhove/rbr-tools/releases/latest' },
  {
    name: 'github(xclhove)',
    url: decodeMulti('YUhSMGNITTZMeTluYVhSb2RXSXVlR05zYUc5MlpTNTBiM0F2ZUdOc2FHOTJaUzl5WW5JdGRHOXZiSE12Y21Wc1pXRnpaWE12YkdGMFpYTjA='),
  },
])

const user = 'xclhove'
const repo = 'rbr-tools'
const githubReleaseInfoList = ref<GithubReleaseInfo[]>([])
const latestReleaseInfo = ref<GithubReleaseInfo | null>(null)

onMounted(() => {
  init()
})

function init() {
  checkCurrentVersion()
  checkLatestVersion()
  getReleaseList()
  getLatestRelease()
}

async function checkCurrentVersion() {
  currentVersion.value = await getVersion()
}

async function checkLatestVersion(showMessage?: boolean) {
  const loadingEnd = loadingStart()
  check({
    timeout: checkTimeout,
  })
    .then((newUpdate) => {
      if (!newUpdate) return
      latestVersion.value = newUpdate?.version

      if (showMessage) {
        ElMessage.success(`最新版本：${latestVersion.value}`)
      }
    })
    .catch((e) => {
      const errorMessage = `${e?.message || e}`
      log_error(`检查更新失败：${errorMessage}`)
      ElMessageBox.alert(errorMessage, '检查更新失败').catch(() => {})
      throw e
    })
    .finally(() => loadingEnd())
}

async function downloadAndInstall() {
  const loadingEnd = loadingStart('准备中...')
  const update = await check({
    timeout: checkTimeout,
  }).finally(() => loadingEnd())
  if (!update) return
  totalDownloadSize.value = 0
  currentDownLoadSize.value = 0
  downloading.value = true
  update
    .downloadAndInstall((progress) => {
      if (progress.event === 'Started') {
        downloading.value = true
        totalDownloadSize.value = progress.data.contentLength as number
      } else if (progress.event === 'Progress') {
        currentDownLoadSize.value += progress.data.chunkLength as number
      } else if (progress.event === 'Finished') {
        downloading.value = false
      }
    })
    .catch((e) => {
      const errorMessage = `${e?.message || e}`
      log_error(`下载失败：${errorMessage}`)
      ElMessageBox.alert(errorMessage, '下载失败').catch(() => {})
      throw e
    })
    .finally(() => {
      downloading.value = false
    })
}

function formatPercentageText(percentage: number) {
  return `${formatBytes(currentDownLoadSize.value)}/${formatBytes(totalDownloadSize.value)} (${percentage.toFixed(2)}%)`
}

function formatBytes(bytes: number) {
  if (bytes === 0) return '0 B'
  const k = 1024
  const sizes = ['B', 'KB', 'MB', 'GB', 'TB', 'PB', 'EB', 'ZB', 'YB']
  const i = Math.floor(Math.log(bytes) / Math.log(k))
  return `${(bytes / Math.pow(k, i)).toFixed(2)} ${sizes[i]}`
}

async function getReleaseList() {
  const loadingEnd = loadingStart('获取插件信息...')
  await axios
    .get<GithubReleaseInfo[]>(`https://api.github.com/repos/${user}/${repo}/releases`, {
      timeout: 5 * 1000,
    })
    .then((r) => {
      githubReleaseInfoList.value = r.data || []
    })
    .catch((e) => {
      const errorMessage = e?.message || e?.toString()
      log_error(errorMessage)
      ElMessage.error(`获取插件信息出错：${errorMessage}`)
    })
    .finally(() => loadingEnd())
}

async function getLatestRelease() {
  const loadingEnd = loadingStart('获取插件最新版本信息...')
  await axios
    .get<GithubReleaseInfo>(`https://api.github.com/repos/${user}/${repo}/releases/latest`, {
      timeout: 5 * 1000,
    })
    .then((r) => {
      latestReleaseInfo.value = r.data
    })
    .catch((e) => {
      const errorMessage = e?.message || e?.toString()
      log_error(errorMessage)
      ElMessage.error(`获取插件最新版本信息出错：${errorMessage}`)
    })
    .finally(() => loadingEnd())
}

function copyDownloadUrl(url: string) {
  writeText(url).then(() => {
    ElMessage.success('已复制链接到剪贴板！')
  })
}
</script>

<template>
  <div v-loading="loading" :element-loading-text="loadingText" class="update-page page-stack">
    <page-header title="检查更新" description="查看当前版本、获取最新版本并浏览更新日志。" />

    <div class="update-summary">
      <div class="version-card">
        <span class="version-card__label">当前版本</span>
        <span class="version-card__value">{{ currentVersion || '未知' }}</span>
      </div>
      <div class="version-card" :class="{ 'is-update': updateAvailable }">
        <span class="version-card__label">最新版本</span>
        <span class="version-card__value">{{ latestVersion || latestReleaseInfo?.tag_name || '未知' }}</span>
      </div>
      <div class="update-actions">
        <el-button :icon="Refresh" type="primary" @click="checkLatestVersion(true)">检查更新</el-button>
        <el-button v-show="updateAvailable && !downloading" :icon="Download" type="success" @click="downloadAndInstall"> 下载并安装新版 </el-button>
        <el-progress
          v-show="downloading"
          :format="formatPercentageText"
          :percentage="downloadPercentage"
          :stroke-width="26"
          :text-inside="true"
          class="update-progress"
        />
      </div>
    </div>

    <section class="update-card">
      <div class="update-card__header">
        <h2 class="update-card__title">下载地址</h2>
        <span class="update-card__hint">点击链接可复制地址</span>
      </div>
      <div class="download-links">
        <div v-for="link in downloadLinkList" :key="link.name" class="download-links__row">
          <span class="download-links__name">{{ link.name }}</span>
          <el-button link type="primary" @click="copyDownloadUrl(link.url)">{{ link.url }}</el-button>
        </div>
      </div>
    </section>

    <section class="update-card">
      <div class="update-card__header">
        <h2 class="update-card__title">更新日志</h2>
      </div>
      <el-table border :data="githubReleaseInfoList" default-expand-all>
        <el-table-column type="expand" width="50" align="center">
          <template #default="{ row }: { row: GithubReleaseInfo }">
            <markdown-preview :model-value="row.body" />
          </template>
        </el-table-column>
        <el-table-column label="版本">
          <template #default="{ row }: { row: GithubReleaseInfo }">
            <div class="release-version">
              <el-tag type="primary">{{ row.tag_name }}</el-tag>
              <el-tag type="success" v-if="row.id === latestReleaseInfo?.id">最新版本</el-tag>
              <el-tag type="success" v-if="row.tag_name === currentVersion">当前版本</el-tag>
            </div>
          </template>
        </el-table-column>
      </el-table>
    </section>
  </div>
</template>

<style lang="scss" scoped>
.update-page {
  padding-bottom: 12px;
}

.update-summary {
  display: grid;
  grid-template-columns: repeat(2, minmax(0, 1fr));
  gap: 12px;
}

.version-card {
  display: flex;
  flex-direction: column;
  gap: 6px;
  padding: 14px 18px;
  border: 1px solid var(--app-border);
  border-radius: var(--app-radius);
  background: var(--app-surface);
  box-shadow: var(--app-shadow-sm);

  &.is-update {
    border-color: #b9e6dd;
    background: linear-gradient(135deg, #ffffff 0%, #f0fdfa 100%);

    .version-card__value {
      color: #0f766e;
    }
  }
}

.version-card__label {
  color: var(--app-text-secondary);
  font-size: 12px;
  letter-spacing: 0.02em;
}

.version-card__value {
  color: #132238;
  font-size: 23px;
  font-weight: 700;
  line-height: 1.3;
  letter-spacing: 0.01em;
  font-variant-numeric: tabular-nums;
}

.update-actions {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  gap: 8px;
  grid-column: 1 / -1;
}

.update-progress {
  flex: 1 1 240px;
  min-width: 180px;
}

.update-card {
  padding: 14px 18px 16px;
  border: 1px solid var(--app-border);
  border-radius: var(--app-radius);
  background: var(--app-surface);
  box-shadow: var(--app-shadow-sm);
}

.update-card__header {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 12px;
  margin-bottom: 10px;
}

.update-card__title {
  display: flex;
  align-items: center;
  gap: 8px;
  margin: 0;
  color: #1a2b42;
  font-size: 14px;
  font-weight: 700;

  &::before {
    content: '';
    width: 3px;
    height: 14px;
    border-radius: 999px;
    background: linear-gradient(180deg, #2dd4bf, #0d9488);
  }
}

.update-card__hint {
  color: var(--app-text-secondary);
  font-size: 11.5px;
}

.download-links {
  display: flex;
  flex-direction: column;
}

.download-links__row {
  display: flex;
  align-items: flex-start;
  gap: 12px;
  padding: 6px 0;
  border-top: 1px solid var(--app-border-soft);

  &:first-child {
    padding-top: 0;
    border-top: none;
  }

  &:last-child {
    padding-bottom: 0;
  }

  .el-button {
    align-self: flex-start;
    justify-content: flex-start;
    height: auto;
    min-width: 0;
    padding: 0;
    font-size: 12px;
    line-height: 1.6;
    text-align: left;
    white-space: normal;
    word-break: break-all;
  }
}

.download-links__name {
  flex: 0 0 112px;
  padding-top: 1px;
  color: #526176;
  font-size: 12px;
  font-weight: 600;
}

.release-version {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  gap: 6px;
}
</style>
