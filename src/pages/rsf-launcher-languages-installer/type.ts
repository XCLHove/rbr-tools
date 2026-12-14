export interface LanguageFile {
  name: string
  file: string
}

export interface LanguageSource {
  sourceName: string
  baseUrl: string
  fileList: LanguageFile[]
}
