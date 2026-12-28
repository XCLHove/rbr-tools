<script lang="ts" setup>
import axios from 'axios'
import { computed, onMounted, ref, watch } from 'vue'
import { loadingStart } from '@/utils/LoadingUtils.ts'
import { log_error } from '@/invoke-apis/file-log.ts'
import { dayjs, ElMessage, ElMessageBox } from 'element-plus'
import {
  checkRBRi18nInstallStatusApi,
  checkRBRi18nRustInstallStatusApi,
  getRBRi18nRustVersionApi,
  getRBRi18nVersionApi,
  installRBRi18nApi,
  installRBRi18nRustApi,
} from '@/invoke-apis/rbri18n-installer.ts'
import { writeText } from '@tauri-apps/plugin-clipboard-manager'
import { Refresh } from '@element-plus/icons-vue'
import useRbrToolsStore from '@/stores/useRbrToolsStore.ts'
import { storeToRefs } from 'pinia'
import RbrInstallPathText from '@/components/rbr-install-path-text/rbr-install-path-text.vue'
import PageReadme from '@/components/page-readme/page-readme.vue'
import ReadmeUrl from './README.md?url'
import { decodeMulti } from '@/utils/base64Utils.ts'
import DonationCodeValidateDialog from '@/components/donation-code-validate-dialog/donation-code-validate-dialog.vue'
import { getConfigApi } from '@/apis/apis.ts'
import PageHeader from '@/components/page-header/page-header.vue'

type ReleaseSource = 'github' | 'gitee'
type TabName = 'rust' | 'rbr'
type InstallStatus = '已安装' | '未安装' | '未知'

interface ReleaseAsset {
  name: string
  browser_download_url: string
  updated_at: string
}

interface ReleaseInfo {
  id: number
  name: string
  updated_at: string
  assets: ReleaseAsset[]
}

interface RawRelease {
  id: number
  name?: string
  tag_name?: string
  updated_at?: string
  created_at?: string
  assets?: {
    name: string
    browser_download_url: string
    updated_at?: string
  }[]
}

const RBR_RUST_REPOS: Record<ReleaseSource, { user: string; repo: string }> = {
  github: { user: 'XCLHove', repo: 'RBRi18n-rust' },
  gitee: { user: 'xclhove', repo: 'RBRi18n-rust' },
}
const RBR_REPO = { user: 'geekerlw', repo: 'RBRi18n' }

const rbrToolsStore = useRbrToolsStore()
const { rbrInstallPath, rbrInstallPathValid } = storeToRefs(rbrToolsStore)

const activeTab = ref<TabName>('rust')
const rustSource = ref<ReleaseSource>('github')

const rustReleaseList = ref<ReleaseInfo[]>([])
const rustCurrentRelease = ref<ReleaseInfo | null>(null)
const rustLatestRelease = ref<ReleaseInfo | null>(null)
const currentRustAssets = computed(() => rustCurrentRelease.value?.assets || [])
const rustInstallStatus = ref<InstallStatus>('未知')
const rustDllVersion = ref('')

const rbrReleaseList = ref<ReleaseInfo[]>([])
const rbrCurrentRelease = ref<ReleaseInfo | null>(null)
const rbrLatestRelease = ref<ReleaseInfo | null>(null)
const currentRbrAssets = computed(() => rbrCurrentRelease.value?.assets || [])
const i18nInstallStatus = ref<InstallStatus>('未知')
const dllVersion = ref('')

const mirrorUrlList = ref<string[]>([decodeMulti('YUhSMGNITTZMeTluYVhSb2RXSXVlR05zYUc5MlpTNTBiM0E9')])
const mirror = ref({
  enable: false,
  url: '',
})

function normalizeRelease(raw: RawRelease, filterAsset?: (asset: ReleaseAsset) => boolean): ReleaseInfo {
  const time = raw.updated_at || raw.created_at || ''
  const assets = (raw.assets || []).map((asset) => ({
    name: asset.name,
    browser_download_url: asset.browser_download_url,
    updated_at: asset.updated_at || time,
  }))
  return {
    id: raw.id,
    name: raw.name || raw.tag_name || '',
    updated_at: time,
    assets: filterAsset ? assets.filter(filterAsset) : assets,
  }
}

function normalizeReleases(rawList: RawRelease[], filterAsset?: (asset: ReleaseAsset) => boolean) {
  return (Array.isArray(rawList) ? rawList : []).map((raw) => normalizeRelease(raw, filterAsset))
}

function isRbrRustPackage(asset: ReleaseAsset) {
  const name = asset.name.toLowerCase()
  return name.startsWith('rbri18n-rust') && name.endsWith('.zip')
}

function buildReleaseApiUrl(source: ReleaseSource, user: string, repo: string, path: string) {
  const base = source === 'github' ? 'https://api.github.com/repos' : 'https://gitee.com/api/v5/repos'
  return `${base}/${user}/${repo}/${path}`
}

async function getConfig() {
  const loadingEnd = loadingStart('获取远程配置...')
  try {
    const config = await getConfigApi()
    mirrorUrlList.value = config.githubMirrors || []
    mirror.value.url = config.githubMirrors?.[0] || ''
  } catch (e: any) {
    ElMessage.warning(`获取远程配置失败：${e?.message || e}`)
  } finally {
    loadingEnd()
  }
}

let rustReleaseRequestId = 0

async function getRustReleaseList(source: ReleaseSource, requestId: number) {
  const loadingEnd = loadingStart('获取插件信息...')
  try {
    const repo = RBR_RUST_REPOS[source]
    const r = await axios.get<RawRelease[]>(buildReleaseApiUrl(source, repo.user, repo.repo, 'releases'), {
      timeout: 5 * 1000,
    })
    if (requestId !== rustReleaseRequestId) return
    rustReleaseList.value = normalizeReleases(r.data, isRbrRustPackage)
  } catch (e: any) {
    if (requestId !== rustReleaseRequestId) return
    const errorMessage = e?.message || e?.toString()
    log_error(`getRustReleaseList(${source}): ${errorMessage}`)
    ElMessage.error(`获取插件信息出错：${errorMessage}`)
  } finally {
    loadingEnd()
  }
}

async function getRustLatestRelease(source: ReleaseSource, requestId: number) {
  const loadingEnd = loadingStart('获取插件最新版本信息...')
  try {
    const repo = RBR_RUST_REPOS[source]
    const r = await axios.get<RawRelease>(buildReleaseApiUrl(source, repo.user, repo.repo, 'releases/latest'), {
      timeout: 5 * 1000,
    })
    if (requestId !== rustReleaseRequestId) return
    rustLatestRelease.value = normalizeRelease(r.data, isRbrRustPackage)
  } catch (e: any) {
    if (requestId !== rustReleaseRequestId) return
    const errorMessage = e?.message || e?.toString()
    log_error(`getRustLatestRelease(${source}): ${errorMessage}`)
    ElMessage.error(`获取插件最新版本信息出错：${errorMessage}`)
  } finally {
    loadingEnd()
  }
}

async function getRustRelease() {
  const source = rustSource.value
  const requestId = ++rustReleaseRequestId
  rustLatestRelease.value = null
  await Promise.all([getRustReleaseList(source, requestId), getRustLatestRelease(source, requestId)])
  if (requestId !== rustReleaseRequestId) return
  rustCurrentRelease.value = rustReleaseList.value.find((info) => info.id === rustLatestRelease.value?.id) || rustReleaseList.value[0] || null
}

async function getRbrReleaseList() {
  const loadingEnd = loadingStart('获取插件信息...')
  try {
    const r = await axios.get<RawRelease[]>(buildReleaseApiUrl('github', RBR_REPO.user, RBR_REPO.repo, 'releases'), {
      timeout: 5 * 1000,
    })
    rbrReleaseList.value = normalizeReleases(r.data)
  } catch (e: any) {
    const errorMessage = e?.message || e?.toString()
    log_error(errorMessage)
    ElMessage.error(`获取插件信息出错：${errorMessage}`)
  } finally {
    loadingEnd()
  }
}

async function getRbrLatestRelease() {
  const loadingEnd = loadingStart('获取插件最新版本信息...')
  try {
    const r = await axios.get<RawRelease>(buildReleaseApiUrl('github', RBR_REPO.user, RBR_REPO.repo, 'releases/latest'), {
      timeout: 5 * 1000,
    })
    rbrLatestRelease.value = normalizeRelease(r.data)
  } catch (e: any) {
    const errorMessage = e?.message || e?.toString()
    log_error(errorMessage)
    ElMessage.error(`获取插件最新版本信息出错：${errorMessage}`)
  } finally {
    loadingEnd()
  }
}

async function getRbrRelease() {
  await Promise.all([getRbrReleaseList(), getRbrLatestRelease()])
  rbrCurrentRelease.value = rbrReleaseList.value.find((info) => info.id === rbrLatestRelease.value?.id) || rbrReleaseList.value[0] || null
}

function dateFormat(date: string) {
  return dayjs(date).format('YYYY-MM-DD HH:mm:ss')
}

async function refreshRBRi18nRustInstallStatus() {
  const loadingEnd = loadingStart('获取插件安装状态...')
  await checkRBRi18nRustInstallStatusApi(rbrInstallPath.value)
    .then((r) => {
      rustInstallStatus.value = r as InstallStatus
      if (rustInstallStatus.value !== '已安装') {
        rustDllVersion.value = ''
      }
    })
    .finally(() => loadingEnd())
  if (rustInstallStatus.value !== '已安装') return
  rustDllVersion.value = await getRBRi18nRustVersionApi(rbrInstallPath.value).finally(loadingStart('获取插件当前版本...'))
}

async function refreshRBRi18nInstallStatus() {
  const loadingEnd = loadingStart('获取插件安装状态...')
  await checkRBRi18nInstallStatusApi(rbrInstallPath.value)
    .then((r) => {
      i18nInstallStatus.value = r as InstallStatus
      if (i18nInstallStatus.value !== '已安装') {
        dllVersion.value = ''
      }
    })
    .finally(() => loadingEnd())
  if (i18nInstallStatus.value !== '已安装') return
  dllVersion.value = await getRBRi18nVersionApi(rbrInstallPath.value).finally(loadingStart('获取插件当前版本...'))
}

async function confirmReinstall(status: InstallStatus) {
  if (status !== '已安装') return true
  return await ElMessageBox.confirm('是否重新安装？', '提示')
    .then(() => true)
    .catch(() => false)
}

async function ensureNoConflictPlugin(pluginName: string, checkStatusApi: (rbrInstallPath: string) => Promise<string>) {
  const status = await checkStatusApi(rbrInstallPath.value).catch(() => null)
  if (status === null) return false
  if (status === '已安装') {
    ElMessage.warning(`已经安装插件【${pluginName}】，请先在启动器【插件】页面禁用插件【${pluginName}】`)
    return false
  }
  return true
}

async function installRust(asset: ReleaseAsset) {
  if (!rbrInstallPathValid.value.valid) {
    ElMessage.error(`请前往配置界面配置正确的 RBR 安装目录！`)
    return
  }

  if (!(await ensureNoConflictPlugin('RBRi18n', checkRBRi18nInstallStatusApi))) return

  if (!(await confirmReinstall(rustInstallStatus.value))) return

  const loadingEnd = loadingStart('正在安装...')
  try {
    await installRBRi18nRustApi(rbrInstallPath.value, getRustDownloadUrl(asset))
    refreshRBRi18nRustInstallStatus().catch(() => {})
    ElMessage.success('安装成功！')
  } catch (e: any) {
    ElMessage.error(`安装失败：${e?.message || e?.toString()}`)
  } finally {
    loadingEnd()
  }
}

async function installRbr(asset: ReleaseAsset) {
  if (!rbrInstallPathValid.value.valid) {
    ElMessage.error(`请前往配置界面配置正确的 RBR 安装目录！`)
    return
  }

  if (!(await ensureNoConflictPlugin('RBRi18n-rust', checkRBRi18nRustInstallStatusApi))) return

  if (!(await confirmReinstall(i18nInstallStatus.value))) return

  const loadingEnd = loadingStart('正在安装...')
  try {
    await installRBRi18nApi(rbrInstallPath.value, replaceWithMirrorUrl(asset.browser_download_url))
    refreshRBRi18nInstallStatus().catch(() => {})
    ElMessage.success('安装成功！')
  } catch (e: any) {
    ElMessage.error(`安装失败：${e?.message || e?.toString()}`)
  } finally {
    loadingEnd()
  }
}

function copyUrl(url: string) {
  writeText(url)
    .then(() => {
      ElMessage.success('已复制下载链接到剪贴板！')
    })
    .catch((e) => {
      const errMsg = e?.message || e?.toString()
      log_error(errMsg)
      ElMessage.error(`复制下载链接到剪贴板出错：${errMsg}`)
    })
}

function mirrorUrlFetchSuggestions(queryString: string, callback: Function) {
  const list = mirrorUrlList.value
    .filter((url) => url.includes(queryString))
    .map((url) => ({
      value: url,
    }))
  callback(list)
}

function replaceWithMirrorUrl(url: string) {
  if (!mirror.value.enable) return url
  if (!mirror.value.url) return url
  return url.replace('https://github.com', mirror.value.url)
}

function getRustDownloadUrl(asset: ReleaseAsset) {
  // 只有 GitHub 源支持通过镜像站下载，Gitee 源直接使用 Gitee 地址
  if (rustSource.value !== 'github') return asset.browser_download_url
  return replaceWithMirrorUrl(asset.browser_download_url)
}

function onChangeMirrorEnable(enable: boolean) {
  if (!enable) return
  ElMessage.warning('使用镜像时建议关闭加速器或相关程序否则会下载失败！')
}

let rbrReleaseLoaded = false
watch(activeTab, async (tab) => {
  if (tab !== 'rbr' || rbrReleaseLoaded) return
  rbrReleaseLoaded = true
  await getRbrRelease().catch(() => {})
})

watch(rustSource, async () => {
  rustReleaseList.value = []
  rustCurrentRelease.value = null
  rustLatestRelease.value = null
  await getRustRelease().catch(() => {})
})

onMounted(async () => {
  await rbrToolsStore.waitingLoad()
  getConfig().catch(() => {})
  refreshRBRi18nInstallStatus().catch(() => {})
  await Promise.all([getRustRelease().catch(() => {}), refreshRBRi18nRustInstallStatus().catch(() => {})])
})
</script>

<template>
  <div class="home-page page-stack w-full h-full">
    <page-header title="RBR 汉化一键安装" description="选择 RBRi18n-rust 或 RBRi18n 的插件版本，一键完成安装。" />
    <el-tabs v-model="activeTab" class="rbri18n-installer-tabs">
      <el-tab-pane label="RBRi18n-rust" name="rust">
        <div class="installer-pane h-full flex flex-col">
          <div class="toolbar">
            <rbr-install-path-text />
            <div class="release-bar">
              <el-tag
                :type="!rbrInstallPathValid.valid ? 'danger' : rustInstallStatus === '已安装' ? 'success' : 'warning'"
                class="text-nowrap"
                size="large"
              >
                <span class="status-tag__text">{{
                  !rbrInstallPathValid.valid ? rbrInstallPathValid.message : rustInstallStatus + (rustDllVersion ? `(${rustDllVersion})` : '')
                }}</span>
              </el-tag>
              <el-select v-model="rustCurrentRelease" placeholder="请选择版本" value-key="id">
                <el-option v-for="item in rustReleaseList" :key="item.id" :label="item.name" :value="item">
                  {{ item.name }}{{ item.id === rustLatestRelease?.id ? '(最新)' : '' }}({{ dateFormat(item.updated_at) }})
                </el-option>

                <template #prefix>版本</template>
              </el-select>
              <el-button :icon="Refresh" type="primary" @click="getRustRelease">重新获取插件信息</el-button>
            </div>
          </div>
          <el-tabs v-model="rustSource" class="rust-source-tabs">
            <el-tab-pane label="GitHub 源" name="github">
              <div class="mirror-bar">
                <el-checkbox
                  v-model="mirror.enable"
                  label="使用镜像地址(推荐开启)"
                  :value="true"
                  @change="(v: any) => onChangeMirrorEnable(v)"
                ></el-checkbox>
                <el-autocomplete
                  :disabled="!mirror.enable"
                  v-model="mirror.url"
                  placeholder="请输入镜像地址"
                  :fetch-suggestions="mirrorUrlFetchSuggestions"
                ></el-autocomplete>
              </div>
              <el-table :data="currentRustAssets" border class="release-table" default-expand-all show-overflow-tooltip>
                <el-table-column type="expand">
                  <template #default="{ row }">
                    <el-button link type="primary" @click="copyUrl(getRustDownloadUrl(row))">{{ getRustDownloadUrl(row) }}</el-button>
                  </template>
                </el-table-column>
                <el-table-column label="文件名称" prop="name"></el-table-column>
                <el-table-column label="上传时间" prop="updated_at" width="200">
                  <template #default="{ row }">
                    {{ dateFormat(row.updated_at) }}
                  </template>
                </el-table-column>
                <el-table-column align="center" fixed="right" label="操作" width="100">
                  <template #default="{ row }">
                    <div class="flex justify-center">
                      <el-button type="primary" @click="installRust(row)">安装</el-button>
                    </div>
                  </template>
                </el-table-column>
              </el-table>
            </el-tab-pane>
            <el-tab-pane label="Gitee 源" name="gitee">
              <el-table :data="currentRustAssets" border class="release-table" default-expand-all show-overflow-tooltip>
                <el-table-column type="expand">
                  <template #default="{ row }">
                    <el-button link type="primary" @click="copyUrl(getRustDownloadUrl(row))">{{ getRustDownloadUrl(row) }}</el-button>
                  </template>
                </el-table-column>
                <el-table-column label="文件名称" prop="name"></el-table-column>
                <el-table-column label="上传时间" prop="updated_at" width="200">
                  <template #default="{ row }">
                    {{ dateFormat(row.updated_at) }}
                  </template>
                </el-table-column>
                <el-table-column align="center" fixed="right" label="操作" width="100">
                  <template #default="{ row }">
                    <div class="flex justify-center">
                      <el-button type="primary" @click="installRust(row)">安装</el-button>
                    </div>
                  </template>
                </el-table-column>
              </el-table>
            </el-tab-pane>
          </el-tabs>
        </div>
      </el-tab-pane>
      <el-tab-pane label="RBRi18n" name="rbr">
        <div class="installer-pane h-full flex flex-col">
          <div class="toolbar">
            <rbr-install-path-text />
            <div class="release-bar">
              <el-tag
                :type="!rbrInstallPathValid.valid ? 'danger' : i18nInstallStatus === '已安装' ? 'success' : 'warning'"
                class="text-nowrap"
                size="large"
              >
                <span class="status-tag__text">{{
                  !rbrInstallPathValid.valid ? rbrInstallPathValid.message : i18nInstallStatus + (dllVersion ? `(${dllVersion})` : '')
                }}</span>
              </el-tag>
              <el-select v-model="rbrCurrentRelease" placeholder="请选择版本" value-key="id">
                <el-option v-for="item in rbrReleaseList" :key="item.id" :label="item.name" :value="item">
                  {{ item.name }}{{ item.id === rbrLatestRelease?.id ? '(最新)' : '' }}({{ dateFormat(item.updated_at) }})
                </el-option>

                <template #prefix>版本</template>
              </el-select>
              <el-button :icon="Refresh" type="primary" @click="getRbrRelease">重新获取插件信息</el-button>
            </div>
          </div>
          <div class="mirror-bar">
            <el-checkbox
              v-model="mirror.enable"
              label="使用镜像地址(推荐开启)"
              :value="true"
              @change="(v: any) => onChangeMirrorEnable(v)"
            ></el-checkbox>
            <el-autocomplete
              :disabled="!mirror.enable"
              v-model="mirror.url"
              placeholder="请输入镜像地址"
              :fetch-suggestions="mirrorUrlFetchSuggestions"
            ></el-autocomplete>
          </div>
          <el-table :data="currentRbrAssets" border class="release-table release-table--pane" default-expand-all show-overflow-tooltip>
            <el-table-column type="expand">
              <template #default="{ row }">
                <el-button link type="primary" @click="copyUrl(replaceWithMirrorUrl(row.browser_download_url))">{{
                  replaceWithMirrorUrl(row.browser_download_url)
                }}</el-button>
              </template>
            </el-table-column>
            <el-table-column label="文件名称" prop="name"></el-table-column>
            <el-table-column label="上传时间" prop="updated_at" width="200">
              <template #default="{ row }">
                {{ dateFormat(row.updated_at) }}
              </template>
            </el-table-column>
            <el-table-column align="center" fixed="right" label="操作" width="100">
              <template #default="{ row }">
                <div class="flex justify-center">
                  <el-button type="primary" @click="installRbr(row)">安装</el-button>
                </div>
              </template>
            </el-table-column>
          </el-table>
          <page-readme :url="ReadmeUrl" />
        </div>
      </el-tab-pane>
    </el-tabs>

    <donation-code-validate-dialog nullable />
  </div>
</template>

<style lang="scss" scoped>
.status-tag__text {
  display: inline-flex;
  white-space: nowrap;
}

.installer-pane {
  gap: 12px;
  min-height: 0;
}

.installer-pane > .release-table {
  margin-top: 0;
}

.rbri18n-installer-tabs {
  flex: 1;
  min-height: 0;
  display: flex;
  flex-direction: column;

  :deep(.el-tabs__content) {
    flex: 1;
    min-height: 0;
    overflow-y: auto;
  }

  :deep(.el-tab-pane) {
    height: 100%;
  }

  .rust-source-tabs {
    flex: 1;
    min-height: 0;
    display: flex;
    flex-direction: column;

    :deep(.el-tabs__header) {
      margin-bottom: 8px;
    }

    :deep(.el-tabs__content) {
      overflow-y: auto;
    }
  }
}
</style>
