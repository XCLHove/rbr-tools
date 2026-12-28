<script lang="ts" setup>
import { onMounted } from 'vue'
import { open } from '@tauri-apps/plugin-dialog'
import { log_error } from '@/invoke-apis/file-log.ts'
import { ElMessage } from 'element-plus'
import useRbrToolsStore from '@/stores/useRbrToolsStore.ts'
import { storeToRefs } from 'pinia'
import PageHeader from '@/components/page-header/page-header.vue'

const rbrToolsStore = useRbrToolsStore()
const { rbrInstallPath, rbrInstallPathValid } = storeToRefs(rbrToolsStore)

function selectRbrInstallPath() {
  open({
    title: '选择 RBR 安装目录',
    directory: true,
    defaultPath: rbrInstallPath.value,
  })
    .then((path) => {
      rbrInstallPath.value = path || rbrInstallPath.value
    })
    .catch((e) => {
      const errMsg = e?.message || e?.toString()
      log_error(errMsg)
      ElMessage.error(errMsg)
    })
}

onMounted(() => rbrToolsStore.load())
</script>

<template>
  <div class="config-page page-stack w-full h-full">
    <page-header title="配置" description="设置 RBR 安装目录与关闭程序时的行为。" />
    <el-scrollbar class="config-scroll flex-1 min-h-0">
      <el-descriptions class="settings-table" :column="1" border direction="horizontal" label-width="150">
        <el-descriptions-item label="RBR 安装目录">
          <div class="path-field">
            <div class="path-field__row">
              <el-input v-model="rbrInstallPath" class="flex-1" :rows="1" placeholder="请选择 RBR 安装路径" type="textarea"></el-input>
              <el-button type="primary" @click="selectRbrInstallPath">选择</el-button>
            </div>
            <el-text v-show="!rbrInstallPathValid.valid" class="text-wrap" style="align-self: flex-start" type="danger">
              {{ rbrInstallPathValid.message }}
            </el-text>
          </div>
        </el-descriptions-item>
        <el-descriptions-item label="关闭程序时">
          <el-radio-group v-model="rbrToolsStore.closeBehavior">
            <el-radio value="minimize">最小化</el-radio>
            <el-radio value="exit">退出</el-radio>
          </el-radio-group>
        </el-descriptions-item>
      </el-descriptions>
    </el-scrollbar>
    <div class="page-footer-actions">
      <el-button type="primary" @click="rbrToolsStore.save()">保存</el-button>
    </div>
  </div>
</template>

<style lang="scss" scoped>
.config-scroll {
  padding-right: 6px;
}

.path-field {
  display: flex;
  flex-direction: column;
  gap: 6px;
  width: 100%;
}

.path-field__row {
  display: flex;
  align-items: flex-start;
  gap: 8px;
  width: 100%;

  .el-button {
    flex: none;
  }
}
</style>
