<template>
  <div class="home-page">
    <page-readme variant="hero" :url="ReadmeUrl" />
  </div>
</template>

<script setup>
import ReadmeUrl from './README.md?url'
import PageReadme from '@/components/page-readme/page-readme.vue'
</script>

<style lang="scss" scoped>
.home-page {
  width: 100%;
}
</style>
