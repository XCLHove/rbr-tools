<template>
  <div class="not-found">
    <div class="not-found__card">
      <div class="not-found__code" aria-hidden="true">404</div>
      <el-text class="not-found__title" size="large">页面不存在</el-text>
      <el-text class="not-found__path" type="danger">{{ path }}</el-text>
      <el-button class="not-found__action" type="primary" @click="toHome">返回首页</el-button>
    </div>
  </div>
</template>

<script lang="ts" setup>
import { computed } from 'vue'
import router from '@/router'

const path = computed(() => router.currentRoute.value.path)

function toHome() {
  router.push('/')
}
</script>

<style lang="scss" scoped>
.not-found {
  display: flex;
  align-items: center;
  justify-content: center;
  width: 100%;
  height: 100%;
  min-height: 360px;
}

.not-found__card {
  display: flex;
  flex-direction: column;
  align-items: center;
  gap: 8px;
  width: min(100%, 420px);
  padding: 34px 40px 38px;
  border: 1px solid var(--app-border);
  border-radius: 18px;
  background: var(--app-surface);
  box-shadow: var(--app-shadow-md);
}

.not-found__code {
  margin-bottom: 4px;
  color: #dbe7ee;
  font-size: 68px;
  font-weight: 800;
  line-height: 1;
  letter-spacing: 0.04em;
}

.not-found__title {
  color: var(--app-text);
  font-size: 17px;
  font-weight: 700;
}

.not-found__path {
  display: block;
  max-width: 100%;
  overflow: hidden;
  margin-bottom: 12px;
  padding: 3px 10px;
  border-radius: 7px;
  background: #fef2f2;
  font-family: Consolas, 'SFMono-Regular', monospace;
  font-size: 12px;
  text-overflow: ellipsis;
  white-space: nowrap;
}

.not-found__action {
  min-width: 108px;
}
</style>
