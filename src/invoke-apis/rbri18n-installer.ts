import { invokeWrapper } from '@/utils/invokeWrapper.ts'

export const checkRBRi18nInstallStatusApi = (rbrInstallPath: string) => {
  return invokeWrapper<string>('check_rbri18n_install_status', {
    rbrInstallPath,
  })
}

export const installRBRi18nApi = (rbrInstallPath: string, zipFileUrl: string, timeoutSeconds: number = 15) => {
  return invokeWrapper<string>('install_rbri18n', {
    rbrInstallPath,
    zipFileUrl,
    timeoutSeconds,
  })
}

export const getRBRi18nVersionApi = (rbrInstallPath: string) => {
  return invokeWrapper<string>('get_rbri18n_version_api', {
    rbrInstallPath,
  })
}

export const checkRBRi18nRustInstallStatusApi = (rbrInstallPath: string) => {
  return invokeWrapper<string>('check_rbri18n_rust_install_status', {
    rbrInstallPath,
  })
}

export const installRBRi18nRustApi = (rbrInstallPath: string, zipFileUrl: string, timeoutSeconds: number = 15) => {
  return invokeWrapper<string>('install_rbri18n_rust', {
    rbrInstallPath,
    zipFileUrl,
    timeoutSeconds,
  })
}

export const getRBRi18nRustVersionApi = (rbrInstallPath: string) => {
  return invokeWrapper<string>('get_rbri18n_rust_version_api', {
    rbrInstallPath,
  })
}
