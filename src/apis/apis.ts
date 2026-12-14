import { fetch as tauriFetch } from '@tauri-apps/plugin-http'
import { log_warn } from '@/invoke-apis/file-log.ts'

export const getConfigFromGithubApi = () => {
  return tauriFetch(`https://github.com/XCLHove/rbr-tools/releases/download/config/config.json?_t=${Date.now()}`, {
    method: 'GET',
    headers: {
      'Content-Type': 'application/json',
    },
    connectTimeout: 5 * 1000,
  }).then((res) => res.json()) as Promise<Record<any, any>>
}

export const getConfigFromGiteeApi = () => {
  return tauriFetch(`https://gitee.com/xclhove/rbr-tools/releases/download/config/config.json?_t=${Date.now()}`, {
    method: 'GET',
    headers: {
      'Content-Type': 'application/json',
    },
    connectTimeout: 5 * 1000,
  }).then((res) => res.json()) as Promise<Record<any, any>>
}

export const getConfigApi = async () => {
  try {
    const configFromGitee = await getConfigFromGiteeApi()
    return configFromGitee
  } catch (e: any) {
    log_warn(`getConfigApi: ${e?.message || e}`)
  }

  return await getConfigFromGithubApi()
}
