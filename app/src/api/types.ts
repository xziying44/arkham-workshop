// 后端命令面共享类型（与 src-tauri 命令返回结构一一对应）

export interface FileNode {
  name: string
  path: string
  is_dir: boolean
  card_type?: string
  children?: FileNode[]
}

export interface FileInfo {
  name: string
  path: string
  is_dir: boolean
  size: number
  modified?: number
}

export interface WorkspaceInfo {
  directory: string
  name: string
}

export interface GenerateCardResult {
  image: string
  back_image?: string
  box_position: number[][]
}
