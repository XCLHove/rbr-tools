<script setup lang="ts">
import { onMounted, ref } from 'vue'
import { getTauriStore, tauriStoreKey } from '@/utils/tauriStoreUtils.ts'
import { loadingStart } from '@/utils/LoadingUtils.ts'
import { ElMessage } from 'element-plus'
import { validateDonationCode } from '@/utils/DonationCodeUtils.ts'
import router from '@/router'
import PageReadme from '@/components/page-readme/page-readme.vue'
import ReadmeUrl from './README.md?url'

const props = defineProps<{
  nullable?: boolean
}>()
const dialogVisible = ref(false)
const donationCode = ref('')

async function validate() {
  const tauriStore = await getTauriStore()
  const code = (await tauriStore.get<string>(tauriStoreKey.RBR_TOOLS_DONATION_CODE)) || donationCode.value

  if (!code) {
    ElMessage.warning('请填写捐赠码！')
    dialogVisible.value = true
    return
  }
  const valid = validateDonationCode(code)
  if (!valid) {
    ElMessage.error('捐赠码无效！')
    dialogVisible.value = true
    return
  }
  await tauriStore.set(tauriStoreKey.RBR_TOOLS_DONATION_CODE, code)
  ElMessage.success(`感谢捐赠，${valid.username}！`)
  dialogVisible.value = false
}

function doValidate() {
  const loadingEnd = loadingStart('校验捐赠码...')
  validate().finally(() => loadingEnd())
}

function beforeClose(_done: () => void) {
  if (props.nullable) dialogVisible.value = false
  else router.replace('/')
}

onMounted(() => {
  doValidate()
})
</script>

<template>
  <el-dialog
    :model-value="dialogVisible"
    title="捐赠"
    :close-on-click-modal="false"
    :close-on-press-escape="false"
    :before-close="beforeClose"
    draggable
    style="width: 500px"
    align-center
  >
    <div class="donation">
      <div class="donation__input">
        <el-input type="textarea" v-model="donationCode" :rows="1" placeholder="请输入捐赠码"></el-input>
        <el-button type="primary" @click="validate">校验</el-button>
      </div>
      <el-scrollbar class="donation__readme">
        <page-readme :url="ReadmeUrl" />
      </el-scrollbar>
    </div>
  </el-dialog>
</template>

<style scoped lang="scss">
.donation {
  display: flex;
  flex-direction: column;
  gap: 14px;
}

.donation__input {
  display: flex;
  align-items: flex-start;
  gap: 8px;

  .el-input {
    flex: 1;
    min-width: 0;
  }

  .el-button {
    flex: none;
  }
}

.donation__readme {
  :deep(.page-readme) {
    padding: 12px 16px;
    border-color: var(--app-border-soft);
    background: #f8fafc;
    box-shadow: none;
  }
}
</style>
