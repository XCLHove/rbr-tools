<script lang="ts" setup>
type PageHeaderProps = {
  title: string
  description?: string
}

defineProps<PageHeaderProps>()
</script>

<template>
  <header class="page-header">
    <div class="page-header__copy">
      <h1 class="page-header__title">{{ title }}</h1>
      <p v-if="description" class="page-header__description">{{ description }}</p>
    </div>
    <div v-if="$slots.extra" class="page-header__extra">
      <slot name="extra" />
    </div>
  </header>
</template>

<style lang="scss" scoped>
.page-header {
  display: flex;
  align-items: flex-start;
  justify-content: space-between;
  gap: 16px;
  flex-shrink: 0;
}

.page-header__title {
  display: flex;
  align-items: center;
  gap: 10px;
  margin: 0;
  color: #132238;
  font-size: 21px;
  font-weight: 700;
  line-height: 1.35;
  letter-spacing: 0.01em;

  &::before {
    content: '';
    flex: none;
    width: 4px;
    height: 20px;
    border-radius: 999px;
    background: linear-gradient(180deg, #2dd4bf 0%, #0d9488 100%);
    box-shadow: 0 0 0 3px rgba(20, 184, 166, 0.12);
  }
}

.page-header__description {
  margin: 4px 0 0 14px;
  color: var(--app-text-secondary);
  font-size: 12.5px;
  line-height: 1.6;
}

.page-header__extra {
  flex: none;
}
</style>
