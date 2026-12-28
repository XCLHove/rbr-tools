<script lang="ts" setup>
import LayoutMenu from '@/layout/layout-menu/layout-menu.vue'
import useElementPlusStore from '@/stores/useElementPlusStore.ts'
import { storeToRefs } from 'pinia'
import { useRoute } from 'vue-router'
import { onMounted } from 'vue'
import { checkUpdate } from '@/utils/checkUpdate.ts'
import AdCarousel from '@/components/ad-carousel/ad-carousel.vue'
const elementPlusStore = useElementPlusStore()
const { buttonConfig, locale, messageConfig } = storeToRefs(elementPlusStore)
const route = useRoute()

onMounted(() => {
  checkUpdate()
})
</script>

<template>
  <el-config-provider :button="buttonConfig" :locale="locale" :message="messageConfig">
    <div class="frp-manager">
      <div class="app-shell">
        <aside class="sidebar">
          <div class="brand">
            <span class="brand__mark" aria-hidden="true">
              <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round">
                <path d="M4.5 17.5a8.5 8.5 0 1 1 15 0" />
                <path d="M12 14l4.4-4.4" />
                <circle cx="12" cy="14" r="1.7" fill="currentColor" stroke="none" />
              </svg>
            </span>
            <span class="brand__copy">
              <span class="brand__name">RBR Tools</span>
              <span class="brand__caption">RALLY WORKBENCH</span>
            </span>
          </div>
          <div class="sidebar__nav">
            <el-scrollbar class="size-full-scrollbar">
              <layout-menu />
            </el-scrollbar>
          </div>
          <div class="sidebar__footer">
            <div class="sidebar__ad">
              <ad-carousel style="height: 100px" />
            </div>
          </div>
        </aside>
        <main class="page">
          <el-scrollbar class="page-scroll size-full-scrollbar">
            <div class="page-body">
              <router-view :key="route.fullPath" />
            </div>
          </el-scrollbar>
        </main>
      </div>
    </div>
  </el-config-provider>
</template>

<style lang="scss" scoped>
.frp-manager {
  width: 100vw;
  height: 100vh;
  overflow: hidden;
  background: var(--app-bg);
}

.app-shell {
  display: flex;
  width: 100%;
  height: 100%;
  overflow: hidden;
}

.sidebar {
  position: relative;
  display: flex;
  flex-direction: column;
  flex: 0 0 228px;
  width: 228px;
  height: 100%;
  overflow: hidden;
  color: #e2e8f0;
  background:
    radial-gradient(120% 55% at 0% 0%, rgba(45, 212, 191, 0.16) 0%, transparent 60%),
    linear-gradient(180deg, var(--app-sidebar-from) 0%, #0f2236 52%, var(--app-sidebar-to) 100%);
  box-shadow: 6px 0 24px rgba(15, 23, 42, 0.1);

  &::after {
    content: '';
    position: absolute;
    inset: 0 auto 0 0;
    width: 1px;
    background: rgba(255, 255, 255, 0.05);
    pointer-events: none;
  }
}

.brand {
  position: relative;
  z-index: 1;
  display: flex;
  align-items: center;
  gap: 11px;
  flex: none;
  padding: 20px 18px 16px;
}

.brand__mark {
  display: grid;
  place-items: center;
  flex: none;
  width: 40px;
  height: 40px;
  border-radius: 12px;
  color: #063c37;
  background: linear-gradient(140deg, #5eead4 0%, #2dd4bf 45%, #10a79a 100%);
  box-shadow:
    0 8px 20px -8px rgba(45, 212, 191, 0.65),
    inset 0 1px 0 rgba(255, 255, 255, 0.45);

  svg {
    width: 26px;
    height: 26px;
  }
}

.brand__copy {
  display: flex;
  flex-direction: column;
  min-width: 0;
  line-height: 1.2;
}

.brand__name {
  color: #f8fafc;
  font-size: 17px;
  font-weight: 700;
  letter-spacing: 0.02em;
  white-space: nowrap;
}

.brand__caption {
  margin-top: 4px;
  color: rgba(153, 219, 214, 0.62);
  font-size: 9px;
  font-weight: 600;
  letter-spacing: 0.18em;
  white-space: nowrap;
}

.sidebar__nav {
  position: relative;
  z-index: 1;
  flex: 1;
  min-height: 0;
  padding: 2px 12px 0;
}

.sidebar__nav :deep(.el-scrollbar__thumb) {
  background-color: rgba(148, 163, 184, 0.32);

  &:hover {
    background-color: rgba(94, 234, 212, 0.55);
  }
}

.sidebar__footer {
  position: relative;
  z-index: 1;
  flex: none;
  padding: 12px 14px 14px;
}

.sidebar__ad {
  overflow: hidden;
  border: 1px solid rgba(148, 163, 184, 0.16);
  border-radius: 12px;
  background: #0a1625;
  box-shadow: 0 10px 24px -16px rgba(0, 0, 0, 0.7);
}

.page {
  position: relative;
  display: flex;
  flex-direction: column;
  flex: 1;
  min-width: 0;
  height: 100%;
  padding: 16px 20px 12px 18px;
  background:
    radial-gradient(65% 45% at 100% 0%, rgba(20, 184, 166, 0.09) 0%, transparent 70%),
    radial-gradient(50% 40% at 0% 100%, rgba(59, 130, 246, 0.06) 0%, transparent 70%), var(--app-bg);
}

.page-scroll {
  flex: 1;
  min-height: 0;
  min-width: 0;
}

.page-body {
  box-sizing: border-box;
  height: 100%;
  padding: 2px 4px 6px 2px;
}

@media (max-width: 860px) {
  .sidebar {
    flex-basis: 204px;
    width: 204px;
  }

  .page {
    padding-right: 14px;
  }
}

@media (max-height: 600px) {
  .brand {
    gap: 10px;
    padding: 12px 18px 10px;
  }

  .brand__mark {
    width: 34px;
    height: 34px;
    border-radius: 10px;

    svg {
      width: 22px;
      height: 22px;
    }
  }

  .brand__name {
    font-size: 16px;
  }

  .brand__caption {
    margin-top: 3px;
    font-size: 8px;
  }

  .sidebar__nav {
    padding-top: 0;
  }

  .sidebar__footer {
    padding: 8px 14px;
  }
}
</style>
