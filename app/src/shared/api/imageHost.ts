// GitHub 图床命令封装（接口 + mock）
import { invoke } from '@tauri-apps/api/core'

/** 图床状态（mock 模式下 mock=true） */
export interface ImageHostStatus {
  is_authenticated: boolean
  username: string | null
  has_token: boolean
  last_error: string
  mock?: boolean
}

/** 连通性检测结果 */
export interface ImageHostCheck {
  reachable: boolean
  status: number
  mock?: boolean
}

/** 上传结果 */
export interface ImageUploadResult {
  download_url: string
  mock?: boolean
}

/** 登录并取状态 */
export const githubImageLogin = (token: string) =>
  invoke<ImageHostStatus>('github_image_login', { token })

/** 图床连通性检测 */
export const githubImageCheck = (token: string, repo: string, branch = 'main') =>
  invoke<ImageHostCheck>('github_image_check', { token, repo, branch })

/** 上传图片（返回直链 URL） */
export const githubUploadImage = (
  token: string,
  imagePath: string,
  repo: string,
  branch = 'main',
  folder = 'images',
) =>
  invoke<ImageUploadResult>('github_upload_image', {
    token,
    imagePath,
    repo,
    branch,
    folder,
  })
