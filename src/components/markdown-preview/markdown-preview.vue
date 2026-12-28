<script setup lang="ts">
import { MdPreview } from 'md-editor-v3'
import 'md-editor-v3/lib/preview.css'
</script>

<template>
  <md-preview class="markdown-preview" v-bind="$attrs" />
</template>

<style scoped lang="scss">
.markdown-preview {
  :deep(.md-editor) {
    background: transparent;
    color: #43536a;
    font-family: inherit;
  }

  :deep(.md-editor-preview-wrapper) {
    overflow: visible;
  }

  :deep(.md-editor-preview) {
    padding: 0;
    color: #43536a;
    font-family: inherit;
    font-size: 13px;
    line-height: 1.75;
    word-break: break-word;
  }

  :deep(.md-editor-preview > :first-child) {
    margin-top: 0;
  }

  :deep(.md-editor-preview > :last-child) {
    margin-bottom: 0;
  }

  :deep(.md-editor-preview h1),
  :deep(.md-editor-preview h2),
  :deep(.md-editor-preview h3),
  :deep(.md-editor-preview h4) {
    margin: 14px 0 6px;
    padding: 0;
    border: none;
    color: #17243a;
    font-weight: 700;
  }

  :deep(.md-editor-preview h1) {
    font-size: 18px;
  }

  :deep(.md-editor-preview h2) {
    font-size: 16px;
  }

  :deep(.md-editor-preview h3) {
    font-size: 14px;
  }

  :deep(.md-editor-preview p) {
    margin: 8px 0;
  }

  :deep(.md-editor-preview a) {
    color: var(--el-color-primary);
  }

  :deep(.md-editor-preview ul),
  :deep(.md-editor-preview ol) {
    margin: 8px 0;
    padding-left: 1.35em;
  }

  :deep(.md-editor-preview li) {
    margin: 4px 0;
  }

  :deep(.md-editor-preview img) {
    max-width: 100%;
    border-radius: 8px;
  }

  :deep(.md-editor-preview code) {
    border-radius: 5px;
    font-size: 0.92em;
  }

  :deep(.md-editor-preview blockquote) {
    margin: 10px 0;
    padding: 8px 14px;
    border-left: 3px solid #5eead4;
    border-radius: 10px;
    background: #f0fbf9;
    color: #4a5e73;
  }
}
</style>
