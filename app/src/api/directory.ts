// 目录选择与最近项目命令封装
import { invoke } from '@tauri-apps/api/core'

export const selectDirectory = () => invoke<string | null>('select_directory')

export const getRecentProjects = () => invoke<string[]>('get_recent_projects')

export const removeRecentProject = (directory: string) =>
  invoke<string[]>('remove_recent_project', { directory })

export const clearRecentProjects = () => invoke<void>('clear_recent_projects')
