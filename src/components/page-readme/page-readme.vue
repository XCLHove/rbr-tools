<script lang="ts" setup>
import { MdPreview } from 'md-editor-v3'
import 'md-editor-v3/lib/preview.css'
import { ref, watch } from 'vue'
import axios from 'axios'
import { useLoading } from '@/utils/LoadingUtils.ts'

type PageReadmeProps = {
  url: string
  variant?: 'docs' | 'hero'
}

const props = withDefaults(defineProps<PageReadmeProps>(), {
  variant: 'docs',
})

const { loading, loadingText, loadingStart } = useLoading()
const readmeContent = ref('')

watch(
  () => props.url,
  () => getReadmeContent(),
  {
    immediate: true,
  },
)

function getReadmeContent() {
  const url = props.url
  const loadingEnd = loadingStart()
  axios
    .get(url)
    .then((r) => {
      if (props.url !== props.url) return
      readmeContent.value = r.data
    })
    .finally(() => loadingEnd())
}
</script>

<template>
  <div class="page-readme" :class="`page-readme--${props.variant}`">
    <MdPreview v-loading="loading" :element-loading-text="loadingText" :modelValue="readmeContent" />
  </div>
</template>

<style lang="scss" scoped>
.page-readme {
  :deep(.md-editor) {
    --md-color: #41536a;
    --md-bk-color: transparent;
    --md-theme-link-color: var(--el-color-primary);
    --md-theme-link-hover-color: #0f766e;
    width: 100%;
    color: #41536a;
    background-color: transparent;
    font-family: inherit;
  }

  :deep(.md-editor-preview-wrapper) {
    overflow: visible;
  }

  :deep(.md-editor-preview) {
    --md-theme-link-color: var(--el-color-primary);
    --md-theme-link-hover-color: #0f766e;
    padding: 0;
    color: #43536a;
    font-family: inherit;
    font-size: 13.5px;
    line-height: 1.8;
    word-break: break-word;

    p {
      margin: 10px 0;
    }

    a {
      color: var(--el-color-primary);
      text-decoration: none;

      &:hover {
        text-decoration: underline;
      }
    }

    code {
      border-radius: 5px;
      font-size: 0.92em;
    }

    blockquote {
      margin: 12px 0;
      padding: 8px 14px;
      border-left: 3px solid #5eead4;
      border-radius: 10px;
      background: #f0fbf9;
      color: #4a5e73;
    }

    ul,
    ol {
      margin: 8px 0;
      padding-left: 1.35em;
    }

    li {
      margin: 4px 0;
    }

    strong {
      color: #1e2f45;
    }

    img {
      max-width: 100%;
      border-radius: 10px;
    }

    hr {
      margin: 16px 0;
      border: none;
      border-top: 1px solid var(--app-border);
    }
  }
}

/* Inline documentation block, used under settings and tables */
.page-readme--docs {
  padding: 13px 18px;
  border: 1px solid var(--app-border);
  border-radius: var(--app-radius);
  background: rgba(255, 255, 255, 0.86);
  box-shadow: var(--app-shadow-sm);

  :deep(.md-editor-preview) {
    font-size: 13px;
    line-height: 1.8;
  }

  :deep(.md-editor-preview > :first-child) {
    margin-top: 0;
  }

  :deep(.md-editor-preview > :last-child) {
    margin-bottom: 0;
  }

  :deep(.md-editor-preview h1) {
    margin: 0 0 8px;
    padding: 0;
    border: none;
    color: #17243a;
    font-size: 18px;
    font-weight: 700;
  }

  :deep(.md-editor-preview h2) {
    margin: 14px 0 4px;
    padding: 0;
    border: none;
    color: #17243a;
    font-size: 15px;
    font-weight: 700;
  }

  :deep(.md-editor-preview h3) {
    margin: 12px 0 4px;
    padding: 0;
    border: none;
    color: #17243a;
    font-size: 14px;
    font-weight: 700;
  }

  :deep(.md-editor-preview p) {
    margin: 8px 0;
  }
}

/* Landing page hero with numbered feature rows */
.page-readme--hero {
  :deep(.md-editor-preview) {
    display: grid;
    grid-template-columns: minmax(180px, 232px) minmax(0, 1fr);
    column-gap: 30px;
    row-gap: 0;
    align-items: center;
    counter-reset: rbr-feature;
    font-size: 13.5px;
    line-height: 1.85;
  }

  :deep(.md-editor-preview > h1) {
    grid-column: 1 / -1;
    margin: 0 0 2px;
    padding: 0;
    border: none;
    color: #10233b;
    font-size: 31px;
    font-weight: 800;
    line-height: 1.25;
    letter-spacing: -0.01em;

    &::before {
      content: 'RICHARD BURNS RALLY · TOOLKIT';
      display: block;
      margin-bottom: 10px;
      color: #0d9488;
      font-size: 10px;
      font-weight: 700;
      line-height: 1.4;
      letter-spacing: 0.22em;
    }
  }

  :deep(.md-editor-preview > h1 + p) {
    grid-column: 1 / -1;
    margin: 0;
    color: #41546c;
    font-size: 14px;
    font-weight: 500;
  }

  :deep(.md-editor-preview > p) {
    grid-column: 1 / -1;
    max-width: 720px;
    margin: 4px 0 0;
    color: #5b6c81;
    font-size: 13px;
  }

  :deep(.md-editor-preview > h2) {
    display: flex;
    align-items: center;
    gap: 10px;
    grid-column: 1;
    margin: 0;
    padding: 14px 0;
    border: none;
    color: #152b42;
    font-size: 15px;
    font-weight: 700;
    line-height: 1.45;

    &::before {
      counter-increment: rbr-feature;
      content: counter(rbr-feature, decimal-leading-zero);
      display: inline-flex;
      flex: none;
      align-items: center;
      justify-content: center;
      width: 28px;
      height: 28px;
      border-radius: 9px;
      background: var(--app-accent-soft);
      color: #0f766e;
      font-size: 10.5px;
      font-weight: 700;
      letter-spacing: 0.04em;
    }
  }

  :deep(.md-editor-preview > h2 ~ p) {
    grid-column: 2;
    margin: 0;
    padding: 14px 0;
    color: #5f7086;
    font-size: 13px;
  }
}

@media (max-width: 860px) {
  .page-readme--hero :deep(.md-editor-preview) {
    display: block;
  }

  .page-readme--hero :deep(.md-editor-preview > h1) {
    font-size: 26px;
  }

  .page-readme--hero :deep(.md-editor-preview > h2) {
    margin-top: 18px;
    padding-bottom: 0;
  }

  .page-readme--hero :deep(.md-editor-preview > h2 ~ p) {
    padding-top: 6px;
  }
}
</style>
