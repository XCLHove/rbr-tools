<script setup lang="ts">
import RbrInstallPathText from '@/components/rbr-install-path-text/rbr-install-path-text.vue'
import { CircleCheck, Refresh, RefreshLeft } from '@element-plus/icons-vue'
import { computed, onMounted, ref, watch } from 'vue'
import useRbrToolsStore from '@/stores/useRbrToolsStore.ts'
import { storeToRefs } from 'pinia'
import { listFontFamilyApi, listRbri18nFileApi, listRbri18nRustFileApi, readRbrConfigApi, writeRbrConfigApi } from '@/invoke-apis/rbri18n-config.ts'
import { checkRBRi18nInstallStatusApi, checkRBRi18nRustInstallStatusApi } from '@/invoke-apis/rbri18n-installer.ts'
import { ElMessage } from 'element-plus'
import { parse, stringify } from 'ini'
import { loadingStart } from '@/utils/LoadingUtils.ts'
import { Option } from '@/types/element-plus-data.ts'
import { simpleClone } from '@/utils/simpleClone.ts'
import PageHeader from '@/components/page-header/page-header.vue'

type InstallStatus = '已安装' | '未安装' | '未知'
type TabName = 'rust' | 'rbr'

const activeTab = ref<TabName>('rust')

const rustConfig = ref(getDefaultRbri18nRustConfig())
const rbrConfig = ref(getDefaultRbri18nConfig())
const rustDisableCategories = computed({
  get() {
    return rustConfig.value['RBRi18n-rust'].DisableCategories.split(',').filter((v) => v.trim())
  },
  set(value) {
    rustConfig.value['RBRi18n-rust'].DisableCategories = value.join(',')
  },
})
const rustAutoUpdate = computed({
  get() {
    return parseAutoUpdate(rustConfig.value['RBRi18n-rust'].AutoUpdate)
  },
  set(value) {
    rustConfig.value['RBRi18n-rust'].AutoUpdate = value
  },
})
const DisableCategories = computed({
  get() {
    return rbrConfig.value.RBRi18n.DisableCategories.split(',').filter((v) => v.trim())
  },
  set(value) {
    rbrConfig.value.RBRi18n.DisableCategories = value.join(',')
  },
})

const rbrToolsStore = useRbrToolsStore()
const { rbrInstallPath, rbrInstallPathValid } = storeToRefs(rbrToolsStore)

const languageOptionLabelMap = new Map<string, string>([
  ['zh', '中文（简体）'],
  ['zh-Hant', '中文（繁體）'],
  ['pt', 'Português'],
  ['fi', 'Suomi'],
  ['ru', 'Русский'],
  ['jp', '日本語'],
  ['hu', 'Magyar'],
])
const rustLanguageOptions = ref<Option[]>([])
const languageOptions = ref<Option[]>([])
const disableCategoriesOptions = ref<Option[]>([])
const rustDisableCategoriesOptions = ref<Option[]>([])
const fontFamilyOptions = ref<Option[]>([])
const rustInstallStatus = ref<InstallStatus>('未知')
const i18nInstallStatus = ref<InstallStatus>('未知')

function getDefaultRbri18nRustConfig() {
  return {
    'RBRi18n-rust': {
      Language: 'zh',
      AutoUpdate: true,
      FontFamily: 'SimHei',
      FontSizeSmall: '7',
      FontSizeBig: '8',
      FontSizeDebug: '6',
      FontSizeHeading: '8',
      FontSizeMenu: '8',
      ColorBackground: 'FF323232',
      ColorSelection: 'FFFF0000',
      ColorIcon: 'FFC8C8C8',
      ColorText: 'FFFFFFFF',
      ColorHeading: 'FFFFFFFF',
      DisableCategories: '',
    },
  }
}

function getDefaultRbri18nConfig() {
  return {
    RBRi18n: {
      Language: 'zh',
      FontFamily: 'SimHei',
      FontSizeSmall: '7',
      FontSizeBig: '8',
      FontSizeDebug: '6',
      FontSizeHeading: '8',
      FontSizeMenu: '8',
      ColorBackground: 'FF323232',
      ColorSelection: 'FFFF0000',
      ColorIcon: 'FFC8C8C8',
      ColorText: 'FFFFFFFF',
      ColorHeading: 'FFFFFFFF',
      DisableCategories: '',
    },
  }
}

function parseAutoUpdate(value: unknown) {
  if (typeof value === 'boolean') return value
  if (typeof value === 'number') return value !== 0
  if (typeof value === 'string') {
    const normalized = value
      .trim()
      .replace(/^"(.*)"$/, '$1')
      .trim()
      .toLowerCase()
    if (['false', '0', 'no', 'off'].includes(normalized)) return false
  }
  return true
}

async function checkRBRi18nRustInstallStatus() {
  const loadingEnd = loadingStart('获取插件安装状态...')
  await checkRBRi18nRustInstallStatusApi(rbrInstallPath.value)
    .then((r) => {
      rustInstallStatus.value = r as InstallStatus
      if (rustInstallStatus.value !== '已安装') {
        rustConfig.value = getDefaultRbri18nRustConfig()
        rustLanguageOptions.value = []
      }
    })
    .finally(() => loadingEnd())
}

async function checkRBRi18nInstallStatus() {
  const loadingEnd = loadingStart('获取插件安装状态...')
  await checkRBRi18nInstallStatusApi(rbrInstallPath.value)
    .then((r) => {
      i18nInstallStatus.value = r as InstallStatus
      if (i18nInstallStatus.value !== '已安装') {
        rbrConfig.value = getDefaultRbri18nConfig()
        languageOptions.value = []
      }
    })
    .finally(() => loadingEnd())
}

async function refreshRustConfig(options?: { showMessage?: boolean }) {
  if (!rbrInstallPathValid.value.valid) {
    ElMessage.error(rbrInstallPathValid.value.message)
    return
  }
  await checkRBRi18nRustInstallStatus()
  // 未安装 RBRi18n-rust 时没有可读取的配置，展示未安装状态而不是报错
  if (rustInstallStatus.value !== '已安装') {
    if (options?.showMessage) {
      ElMessage.warning('RBRi18n-rust 未安装，请先安装插件！')
    }
    return
  }
  const loadingEnd = loadingStart('读取 RBRi18n-rust 配置...')
  readRbrConfigApi(rbrInstallPath.value)
    .then((iniText) => {
      const config = parse(iniText)
      const defaults = getDefaultRbri18nRustConfig()
      rustConfig.value = {
        'RBRi18n-rust': Object.assign(defaults['RBRi18n-rust'], config['RBRi18n-rust'] || {}),
      }
      if (options?.showMessage) {
        ElMessage.success('配置读取成功！')
      }
    })
    .finally(() => loadingEnd())
}

async function refreshRbrConfig(options?: { showMessage?: boolean }) {
  if (!rbrInstallPathValid.value.valid) {
    ElMessage.error(rbrInstallPathValid.value.message)
    return
  }
  await checkRBRi18nInstallStatus()
  // 未安装 RBRi18n 时没有可读取的配置，展示未安装状态而不是报错
  if (i18nInstallStatus.value !== '已安装') {
    if (options?.showMessage) {
      ElMessage.warning('RBRi18n 未安装，请先安装插件！')
    }
    return
  }
  const loadingEnd = loadingStart('读取 RBR 配置...')
  readRbrConfigApi(rbrInstallPath.value)
    .then((iniText) => {
      const config = parse(iniText)
      const defaults = getDefaultRbri18nConfig()
      rbrConfig.value = {
        RBRi18n: Object.assign(defaults.RBRi18n, config.RBRi18n || {}),
      }
      if (options?.showMessage) {
        ElMessage.success('配置读取成功！')
      }
    })
    .finally(() => loadingEnd())
}

async function saveConfig(sectionName: 'RBRi18n-rust' | 'RBRi18n', sectionConfig: Record<string, any>, loadingText: string) {
  const loadingEnd = loadingStart(loadingText)
  try {
    // 重新读取整份 INI 后只替换当前插件的配置节，避免覆盖另一个标签页或其他工具写入的配置
    const iniText = await readRbrConfigApi(rbrInstallPath.value)
    const fullConfig = parse(iniText) as Record<string, any>
    fullConfig[sectionName] = simpleClone(sectionConfig)
    await writeRbrConfigApi(rbrInstallPath.value, stringify(fullConfig, { whitespace: true }))
    ElMessage.success('保存完毕！')
  } catch {
    // 读写失败时 invokeWrapper 已经提示错误
    return false
  } finally {
    loadingEnd()
  }
  return true
}

async function saveRustConfig() {
  if (rustInstallStatus.value !== '已安装') {
    ElMessage.warning('RBRi18n-rust 未安装，请先安装插件！')
    return
  }
  if (await saveConfig('RBRi18n-rust', rustConfig.value['RBRi18n-rust'], '保存 RBRi18n-rust 配置...')) {
    await refreshRustConfig().catch(() => {})
  }
}

async function saveRbrConfig() {
  if (i18nInstallStatus.value !== '已安装') {
    ElMessage.warning('RBRi18n 未安装，请先安装插件！')
    return
  }
  if (await saveConfig('RBRi18n', rbrConfig.value.RBRi18n, '保存 RBR 配置...')) {
    await refreshRbrConfig().catch(() => {})
  }
}

function resetRbri18nRustConfig() {
  rustConfig.value = Object.assign(simpleClone(rustConfig.value), getDefaultRbri18nRustConfig())
  ElMessage.success('已重置为默认配置，请自行保存！')
}

function resetRbri18nConfig() {
  rbrConfig.value = Object.assign(simpleClone(rbrConfig.value), getDefaultRbri18nConfig())
  ElMessage.success('已重置为默认配置，请自行保存！')
}

function getFontFamilyOptions() {
  const loadingEnd = loadingStart('获取字体列表...')
  listFontFamilyApi()
    .then((fontFamilyList) => {
      fontFamilyOptions.value = fontFamilyList.map((fontFamily) => {
        return {
          label: fontFamily,
          value: fontFamily,
        }
      })
    })
    .finally(() => loadingEnd())
}

function getRustLanguageOptions() {
  if (!rbrInstallPathValid.value.valid) {
    ElMessage.error(rbrInstallPathValid.value.message)
    return
  }
  // 未安装 RBRi18n-rust 时目录不存在，不读取语言列表避免报错
  if (rustInstallStatus.value !== '已安装') {
    rustLanguageOptions.value = []
    return
  }
  const loadingEnd = loadingStart('获取语言列表...')
  listRbri18nRustFileApi(rbrInstallPath.value)
    .then((fileList) => {
      const languages = fileList
        .filter((fileName) => fileName.startsWith('Translation.') && fileName.endsWith('.json'))
        .map((fileName) => fileName.slice('Translation.'.length, -'.json'.length))
        .filter((language) => language)
      const currentLanguage = rustConfig.value['RBRi18n-rust'].Language
      if (currentLanguage && !languages.includes(currentLanguage)) {
        languages.push(currentLanguage)
      }
      rustLanguageOptions.value = languages.map((language) => {
        const label = languageOptionLabelMap.get(language)
        return {
          label: label || language,
          value: language,
        }
      })
    })
    .finally(() => loadingEnd())
}

function getLanguageOptions() {
  if (!rbrInstallPathValid.value.valid) {
    ElMessage.error(rbrInstallPathValid.value.message)
    return
  }
  // 未安装 RBRi18n 时目录不存在，不读取语言列表避免报错
  if (i18nInstallStatus.value !== '已安装') {
    languageOptions.value = []
    return
  }
  const loadingEnd = loadingStart('获取语言列表...')
  listRbri18nFileApi(rbrInstallPath.value)
    .then((fileList) => {
      fileList = fileList.filter((fileName) => fileName.endsWith('.json'))
      languageOptions.value = fileList
        .map((fileName) => fileName.split('.')[1] || fileName)
        .map((language) => {
          const label = languageOptionLabelMap.get(language)
          return {
            label: label || language,
            value: language,
          }
        })
    })
    .finally(() => loadingEnd())
}

function getDisableCategoriesOptions() {
  const loadingEnd = loadingStart('获取禁用特定翻译类别列表...')
  Promise.resolve()
    .then(() => {
      const options = [
        {
          label: '车辆',
          value: 'cars',
        },
        {
          label: '赛段',
          value: 'stages',
        },
        {
          label: '菜单',
          value: 'menu',
        },
        {
          label: '选项',
          value: 'options',
        },
        {
          label: '调教',
          value: 'tuning',
        },
        {
          label: 'rally',
          value: 'rally',
        },
        {
          label: '天气',
          value: 'weather',
        },
        {
          label: '教程',
          value: 'tutorial',
        },
        {
          label: '每日竞赛',
          value: 'dailystages',
        },
        {
          label: '杂项',
          value: 'misc',
        },
      ]
      disableCategoriesOptions.value = options
      // RBRi18n-rust 的顶层翻译分类没有 menu
      rustDisableCategoriesOptions.value = options.filter((option) => option.value !== 'menu')
    })
    .finally(() => loadingEnd())
}

let rbrTabInitialized = false
watch(activeTab, async (tab) => {
  if (tab !== 'rbr' || rbrTabInitialized) return
  rbrTabInitialized = true
  await refreshRbrConfig().catch(() => {})
  if (rbrInstallPathValid.value.valid) {
    getLanguageOptions()
  }
})

onMounted(async () => {
  await rbrToolsStore.waitingLoad()
  getDisableCategoriesOptions()
  getFontFamilyOptions()
  await refreshRustConfig().catch(() => {})
  if (rbrInstallPathValid.value.valid) {
    getRustLanguageOptions()
  }
})
</script>

<template>
  <div class="page-stack w-full h-full">
    <page-header title="RBR 汉化配置" description="调整 RBRi18n-rust 与 RBRi18n 的语言、字体与界面配色。" />
    <el-tabs v-model="activeTab" class="rbri18n-config-tabs">
      <el-tab-pane label="RBRi18n-rust" name="rust">
        <div class="config-pane h-full flex flex-col">
          <div class="toolbar">
            <rbr-install-path-text />
            <el-tag
              :type="!rbrInstallPathValid.valid ? 'danger' : rustInstallStatus === '已安装' ? 'success' : 'warning'"
              class="text-nowrap"
              size="large"
            >
              {{ !rbrInstallPathValid.valid ? rbrInstallPathValid.message : rustInstallStatus }}
            </el-tag>
            <div class="toolbar__actions">
              <el-button type="primary" :icon="Refresh" @click="refreshRustConfig({ showMessage: true })">刷新配置</el-button>
              <el-button type="success" :icon="CircleCheck" @click="saveRustConfig">保存配置</el-button>
              <el-button type="warning" :icon="RefreshLeft" @click="resetRbri18nRustConfig">默认配置</el-button>
            </div>
          </div>
          <el-scrollbar class="flex-1 min-h-0 settings-scroll">
            <el-descriptions class="settings-table" :column="1" border label-width="150">
              <el-descriptions-item label="语言">
                <el-select v-model="rustConfig['RBRi18n-rust'].Language" :options="rustLanguageOptions" filterable></el-select>
              </el-descriptions-item>
              <el-descriptions-item label="自动更新翻译">
                <el-switch v-model="rustAutoUpdate" active-text="已开启" inactive-text="已关闭" inline-prompt></el-switch>
              </el-descriptions-item>
              <el-descriptions-item label="禁用特定翻译类别">
                <el-select
                  v-model="rustDisableCategories"
                  multiple
                  collapse-tags-tooltip
                  :options="rustDisableCategoriesOptions"
                  filterable
                  placeholder="暂未禁用"
                ></el-select>
              </el-descriptions-item>
              <el-descriptions-item label="字体">
                <el-select v-model="rustConfig['RBRi18n-rust'].FontFamily" :options="fontFamilyOptions" filterable></el-select>
              </el-descriptions-item>
              <el-descriptions-item label="字体大小(大)">
                <el-input v-model="rustConfig['RBRi18n-rust'].FontSizeBig"></el-input>
              </el-descriptions-item>
              <el-descriptions-item label="字体大小(小)">
                <el-input v-model="rustConfig['RBRi18n-rust'].FontSizeSmall"></el-input>
              </el-descriptions-item>
              <el-descriptions-item label="字体大小(调试)">
                <el-input v-model="rustConfig['RBRi18n-rust'].FontSizeDebug"></el-input>
              </el-descriptions-item>
              <el-descriptions-item label="字体大小(标题)">
                <el-input v-model="rustConfig['RBRi18n-rust'].FontSizeHeading"></el-input>
              </el-descriptions-item>
              <el-descriptions-item label="字体大小(菜单)">
                <el-input v-model="rustConfig['RBRi18n-rust'].FontSizeMenu"></el-input>
              </el-descriptions-item>
              <el-descriptions-item label="颜色(背景)">
                <el-color-picker v-model="rustConfig['RBRi18n-rust'].ColorBackground"></el-color-picker>
              </el-descriptions-item>
              <el-descriptions-item label="颜色(标题)">
                <el-color-picker v-model="rustConfig['RBRi18n-rust'].ColorHeading"></el-color-picker>
              </el-descriptions-item>
              <el-descriptions-item label="颜色(图标)">
                <el-color-picker v-model="rustConfig['RBRi18n-rust'].ColorIcon"></el-color-picker>
              </el-descriptions-item>
              <el-descriptions-item label="颜色(选项)">
                <el-color-picker v-model="rustConfig['RBRi18n-rust'].ColorSelection"></el-color-picker>
              </el-descriptions-item>
              <el-descriptions-item label="颜色(文字)">
                <el-color-picker v-model="rustConfig['RBRi18n-rust'].ColorText"></el-color-picker>
              </el-descriptions-item>
            </el-descriptions>
          </el-scrollbar>
        </div>
      </el-tab-pane>
      <el-tab-pane label="RBRi18n" name="rbr">
        <div class="config-pane h-full flex flex-col">
          <div class="toolbar">
            <rbr-install-path-text />
            <el-tag
              :type="!rbrInstallPathValid.valid ? 'danger' : i18nInstallStatus === '已安装' ? 'success' : 'warning'"
              class="text-nowrap"
              size="large"
            >
              {{ !rbrInstallPathValid.valid ? rbrInstallPathValid.message : i18nInstallStatus }}
            </el-tag>
            <div class="toolbar__actions">
              <el-button type="primary" :icon="Refresh" @click="refreshRbrConfig({ showMessage: true })">刷新配置</el-button>
              <el-button type="success" :icon="CircleCheck" @click="saveRbrConfig">保存配置</el-button>
              <el-button type="warning" :icon="RefreshLeft" @click="resetRbri18nConfig">默认配置</el-button>
            </div>
          </div>
          <el-scrollbar class="flex-1 min-h-0 settings-scroll">
            <el-descriptions class="settings-table" :column="1" border label-width="150">
              <el-descriptions-item label="语言">
                <el-select v-model="rbrConfig.RBRi18n.Language" :options="languageOptions" filterable></el-select>
              </el-descriptions-item>
              <el-descriptions-item label="禁用特定翻译类别">
                <el-select
                  v-model="DisableCategories"
                  multiple
                  collapse-tags-tooltip
                  :options="disableCategoriesOptions"
                  filterable
                  placeholder="暂未禁用"
                ></el-select>
              </el-descriptions-item>
              <el-descriptions-item label="字体">
                <el-select v-model="rbrConfig.RBRi18n.FontFamily" :options="fontFamilyOptions" filterable></el-select>
              </el-descriptions-item>
              <el-descriptions-item label="字体大小(大)">
                <el-input v-model="rbrConfig.RBRi18n.FontSizeBig"></el-input>
              </el-descriptions-item>
              <el-descriptions-item label="字体大小(小)">
                <el-input v-model="rbrConfig.RBRi18n.FontSizeSmall"></el-input>
              </el-descriptions-item>
              <el-descriptions-item label="字体大小(调试)">
                <el-input v-model="rbrConfig.RBRi18n.FontSizeDebug"></el-input>
              </el-descriptions-item>
              <el-descriptions-item label="字体大小(标题)">
                <el-input v-model="rbrConfig.RBRi18n.FontSizeHeading"></el-input>
              </el-descriptions-item>
              <el-descriptions-item label="字体大小(菜单)">
                <el-input v-model="rbrConfig.RBRi18n.FontSizeMenu"></el-input>
              </el-descriptions-item>
              <el-descriptions-item label="颜色(背景)">
                <el-color-picker v-model="rbrConfig.RBRi18n.ColorBackground"></el-color-picker>
              </el-descriptions-item>
              <el-descriptions-item label="颜色(标题)">
                <el-color-picker v-model="rbrConfig.RBRi18n.ColorHeading"></el-color-picker>
              </el-descriptions-item>
              <el-descriptions-item label="颜色(图标)">
                <el-color-picker v-model="rbrConfig.RBRi18n.ColorIcon"></el-color-picker>
              </el-descriptions-item>
              <el-descriptions-item label="颜色(选项)">
                <el-color-picker v-model="rbrConfig.RBRi18n.ColorSelection"></el-color-picker>
              </el-descriptions-item>
              <el-descriptions-item label="颜色(文字)">
                <el-color-picker v-model="rbrConfig.RBRi18n.ColorText"></el-color-picker>
              </el-descriptions-item>
            </el-descriptions>
          </el-scrollbar>
        </div>
      </el-tab-pane>
    </el-tabs>
  </div>
</template>

<style scoped lang="scss">
.rbri18n-config-tabs {
  flex: 1;
  min-height: 0;
  display: flex;
  flex-direction: column;

  :deep(.el-tabs__content) {
    flex: 1;
    min-height: 0;
  }

  :deep(.el-tab-pane) {
    height: 100%;
  }
}

.config-pane {
  gap: 12px;
  min-height: 0;
}

.settings-scroll {
  padding-right: 6px;
}
</style>
