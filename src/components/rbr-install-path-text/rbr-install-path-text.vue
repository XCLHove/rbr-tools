<script lang="ts" setup>
import { FolderOpened } from '@element-plus/icons-vue'
import useRbrToolsStore from '@/stores/useRbrToolsStore.ts'
import { storeToRefs } from 'pinia'

defineOptions({
  name: 'rbr-install-path-text',
})

const rbrToolsStore = useRbrToolsStore()
const { rbrInstallPath } = storeToRefs(rbrToolsStore)
</script>

<template>
  <div class="install-path" :class="{ 'is-empty': !rbrInstallPath }" :title="rbrInstallPath || '未配置，请前往【配置】界面配置！'">
    <el-icon class="install-path__icon"><FolderOpened /></el-icon>
    <span class="install-path__label">RBR 安装路径</span>
    <span class="install-path__divider" aria-hidden="true"></span>
    <span class="install-path__value">{{ rbrInstallPath || '未配置，请前往【配置】界面配置！' }}</span>
  </div>
</template>

<style lang="scss" scoped>
.install-path {
  display: flex;
  align-items: center;
  gap: 7px;
  flex: 1 1 210px;
  min-width: 0;
  height: 32px;
  padding: 0 11px;
  border: 1px dashed #cfdbe7;
  border-radius: 9px;
  background: #f8fafc;
  color: #475569;
  font-size: 12.5px;
  line-height: 1;

  &.is-empty {
    border-color: #f0c48b;
    background: #fffaf2;

    .install-path__icon {
      color: #d97706;
    }

    .install-path__value {
      color: #b45309;
      font-weight: 400;
    }
  }
}

.install-path__icon {
  flex: none;
  font-size: 15px;
  color: #0d9488;
}

.install-path__label {
  flex: none;
  color: #7b8a9e;
  font-size: 11.5px;
  letter-spacing: 0.02em;
}

.install-path__divider {
  flex: none;
  width: 1px;
  height: 12px;
  background: #dbe4ee;
}

.install-path__value {
  min-width: 0;
  overflow: hidden;
  color: #24344c;
  font-weight: 500;
  text-overflow: ellipsis;
  white-space: nowrap;
}
</style>
