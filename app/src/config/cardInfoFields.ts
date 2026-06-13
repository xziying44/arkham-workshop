import type { FormField } from './cardTypeConfigs'

// 通用卡牌信息元数据字段（与卡型无关）：渲染引擎已支持但旧表单未暴露。
// name/options.label 用原文中文串（与 cardTypeConfigs 字段约定一致，FieldControl 不过 t()）。
// page_number 不在此列——它已是某卡型字段并归入 basic 组，避免重复。
export const cardInfoFields: FormField[] = [
  { key: 'illustrator', name: '🎨 插画作者', type: 'text' },
  { key: 'footer_copyright', name: '版权信息', type: 'text' },
  { key: 'card_number', name: '📋 卡牌序号', type: 'text' },
  { key: 'encounter_group_number', name: '📋 遭遇组序号', type: 'text' },
  {
    key: 'footer_icon_path',
    name: '底部图标',
    type: 'text',
    helpText: '可选：填写工作区根目录下的 PNG 路径作为页脚图标（优先级高于工作区设置）',
  },
  { key: 'footer_icon_font', name: '页脚图标字体', type: 'text' },
  {
    key: 'investigator_footer_type',
    name: '调查员页脚样式',
    type: 'select',
    showCondition: { field: 'type', value: '调查员', operator: 'equals' },
    options: [
      { label: '普通', value: 'normal' },
      { label: '大画特效', value: 'bigart' },
    ],
  },
  { key: 'quantity', name: '卡牌数量', type: 'number', min: 0 },
]
