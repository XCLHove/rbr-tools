<script lang="ts" setup>
import { getMenus, type Menu } from '@/menu'
import { ElIcon, ElMenuItem, ElSubMenu } from 'element-plus'
import { computed, h } from 'vue'
import router from '@/router'
import { Document as IconDocument, FolderOpened } from '@element-plus/icons-vue'

const defaultActive = computed(() => router.currentRoute.value.path)
const menus = computed(() => getMenus())

function getMenuComponent(menu: Menu) {
  const path = menu.path

  const menuChildren = menu.children || []
  if (menu.isDirectory || menuChildren.length > 0) {
    const icon = menu.icon || (() => h(FolderOpened))
    return h(
      ElSubMenu,
      { index: path },
      {
        title: () => [h(ElIcon, icon), h('span', menu.label)],
        default: () => menuChildren.map((item) => getMenuComponent(item)),
      },
    )
  }

  const icon = menu.icon || (() => h(IconDocument))
  return h(ElMenuItem, { index: path }, { title: () => [h(ElIcon, icon), h('span', menu.label)] })
}
</script>

<template>
  <nav class="layout-menu-nav">
    <div class="layout-menu-nav__caption">工具导航</div>
    <el-menu :default-active="defaultActive" class="layout-menu" router>
      <component :is="getMenuComponent(menu)" v-for="menu in menus" :key="menu.path" />
    </el-menu>
  </nav>
</template>

<style lang="scss" scoped>
.layout-menu-nav {
  padding-bottom: 4px;
}

.layout-menu-nav__caption {
  margin: 4px 10px 8px;
  color: rgba(148, 163, 184, 0.55);
  font-size: 10px;
  font-weight: 600;
  letter-spacing: 0.18em;
}

.layout-menu {
  --el-menu-bg-color: transparent;
  --el-menu-text-color: #b9c8d9;
  --el-menu-active-color: #5eead4;
  --el-menu-hover-bg-color: rgba(148, 163, 184, 0.1);
  --el-menu-item-height: 42px;
  --el-menu-sub-item-height: 38px;
  --el-menu-item-font-size: 13px;
  --el-menu-border-color: transparent;
  border-right: none;
  background: transparent;

  :deep(.el-menu-item),
  :deep(.el-sub-menu__title) {
    position: relative;
    height: 42px;
    line-height: 42px;
    margin-bottom: 4px;
    padding: 0 12px !important;
    border-radius: 10px;
    color: var(--el-menu-text-color);
    font-weight: 500;
    letter-spacing: 0.01em;
    transition:
      color 0.18s ease,
      background-color 0.18s ease;

    .el-icon {
      width: 18px;
      margin-right: 10px;
      font-size: 17px;
      color: rgba(148, 163, 184, 0.85);
      transition: color 0.18s ease;

      svg {
        width: 1em;
        height: 1em;
      }

      img {
        width: 17px;
        height: 17px;
        object-fit: contain;
        border-radius: 4px;
      }
    }
  }

  :deep(.el-menu-item:hover),
  :deep(.el-sub-menu__title:hover) {
    color: #e2e8f0;
    background: rgba(148, 163, 184, 0.1);

    .el-icon {
      color: #7dd3c8;
    }
  }

  :deep(.el-menu-item.is-active) {
    color: var(--el-menu-active-color);
    font-weight: 600;
    background: linear-gradient(90deg, rgba(45, 212, 191, 0.2) 0%, rgba(45, 212, 191, 0.07) 100%);
    box-shadow: inset 0 0 0 1px rgba(94, 234, 212, 0.12);

    .el-icon {
      color: #5eead4;
    }

    &::before {
      content: '';
      position: absolute;
      left: 0;
      top: 50%;
      width: 3px;
      height: 18px;
      margin-top: -9px;
      border-radius: 0 3px 3px 0;
      background: #2dd4bf;
      box-shadow: 0 0 10px rgba(45, 212, 191, 0.6);
    }
  }

  :deep(.el-menu-item:focus-visible) {
    outline: 2px solid rgba(94, 234, 212, 0.7);
    outline-offset: -2px;
  }

  :deep(.el-menu--inline) {
    background: transparent;
  }
}

@media (max-height: 600px) {
  .layout-menu-nav {
    padding-bottom: 0;
  }

  .layout-menu-nav__caption {
    display: none;
  }

  .layout-menu {
    --el-menu-item-height: 35px;
    --el-menu-item-font-size: 12.5px;

    :deep(.el-menu-item),
    :deep(.el-sub-menu__title) {
      height: 35px;
      line-height: 35px;
      margin-bottom: 1px;
    }
  }
}
</style>
