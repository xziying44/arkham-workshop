// 工作区命令封装（与旧 workspace-service 同名导出）
import { invoke } from '@tauri-apps/api/core'
import type { FileInfo, FileNode, WorkspaceInfo } from './types'

export const openWorkspace = (directory: string) =>
  invoke<WorkspaceInfo>('open_workspace', { directory })

export const getFileTree = (includeHidden = false) =>
  invoke<FileNode>('get_file_tree', { includeHidden })

export const createDirectory = (parent: string, name: string) =>
  invoke<void>('create_directory', { parent, name })

export const createFile = (parent: string, name: string, content = '') =>
  invoke<void>('create_file', { parent, name, content })

export const renameItem = (oldPath: string, newName: string) =>
  invoke<void>('rename_item', { oldPath, newName })

export const deleteItem = (path: string) => invoke<void>('delete_item', { path })

export const getFileContent = (path: string) => invoke<string>('read_file', { path })

export const saveFileContent = (path: string, content: string) =>
  invoke<void>('save_file', { path, content })

export const getImageContent = (path: string) => invoke<string>('read_image', { path })

export const getFileInfo = (path: string) => invoke<FileInfo>('get_file_info', { path })
