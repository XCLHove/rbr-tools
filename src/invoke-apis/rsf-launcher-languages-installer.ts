import { invokeWrapper } from '@/utils/invokeWrapper.ts'

export const listRsfLauncherLanguagesFilesApi = (rbrInstallPath: string) => {
  return invokeWrapper<string[]>('list_rsf_launcher_languages_files', {
    rbrInstallPath,
  })
}

export const writeRsfLauncherLanguagesFileApi = (rbrInstallPath: string, fileName: string, content: string) => {
  return invokeWrapper<void>('write_rsf_launcher_languages_file', {
    rbrInstallPath,
    fileName,
    content,
  })
}
