// 内容包数据类型（.pack JSON 结构，与旧格式完全兼容）
import type { FileNode } from '../../shared/api/types'

export type PackageType = 'investigators' | 'player_cards' | 'campaign'
export type PackageStatus = 'draft' | 'alpha' | 'beta' | 'complete' | 'final'

/** 内容包元数据 */
export interface PackageMeta {
  code: string
  name: string
  description: string
  author: string
  language: 'zh' | 'en'
  banner_url: string
  types: PackageType[]
  status: PackageStatus
  date_updated: string
  generator: string
  external_link?: string
}

/** 收录卡（filename 相对工作区） */
export interface PackageCard {
  filename: string
  version?: string
  permanent?: boolean
  exceptional?: boolean
  myriad?: boolean
  exile?: boolean
  [key: string]: unknown
}

/** 遭遇组集 */
export interface EncounterSet {
  code: string
  name: string
  icon_url?: string
  relative_path?: string
  order?: number
  [key: string]: unknown
}

/** 内容包完整结构 */
export interface ContentPackage {
  meta: PackageMeta
  banner_base64: string
  cards?: PackageCard[]
  encounter_sets?: EncounterSet[]
}

/** 列表项 = 数据 + 工作区相对路径 */
export interface PackageFile extends ContentPackage {
  path: string
}

export const PACKAGE_GENERATOR = 'Arkham Workshop'

/** 默认元数据 */
export function defaultMeta(): PackageMeta {
  return {
    code: '',
    name: '',
    description: '',
    author: '',
    language: 'zh',
    banner_url: '',
    types: [],
    status: 'final',
    date_updated: new Date().toISOString(),
    generator: PACKAGE_GENERATOR,
  }
}

/** 解析 .pack 内容（补齐缺省字段，保留未知字段透传） */
export function parsePackage(content: string, path: string): PackageFile {
  const raw = JSON.parse(content) as Partial<ContentPackage>
  return {
    meta: { ...defaultMeta(), ...(raw.meta ?? {}) },
    banner_base64: raw.banner_base64 ?? '',
    cards: raw.cards ?? [],
    encounter_sets: raw.encounter_sets ?? [],
    path,
  }
}

/** 序列化为 .pack 文件内容（剔除 path 字段） */
export function serializePackage(pkg: PackageFile): string {
  const data: ContentPackage = {
    meta: pkg.meta,
    banner_base64: pkg.banner_base64,
    cards: pkg.cards,
    encounter_sets: pkg.encounter_sets,
  }
  return JSON.stringify(data, null, 2)
}

/** 文件树中的内容项：名称 + 工作区相对路径 */
export interface ContentFile {
  name: string
  path: string
}

/** 从文件树递归收集全部 .card 文件 */
export function collectCards(node: FileNode, out: ContentFile[] = []): ContentFile[] {
  if (node.card_type || node.name.endsWith('.card')) {
    out.push({ name: node.name.replace(/\.card$/, ''), path: node.path })
  }
  node.children?.forEach((c) => collectCards(c, out))
  return out
}

/** 编号方案项 */
export interface NumberingPlanItem {
  filename: string
  name: string
  type: string
  class: string
  encounter_group: string
  encounter_group_number: string
  card_number: string
  quantity: number
  footer_copyright?: string
  footer_icon_path?: string
}
