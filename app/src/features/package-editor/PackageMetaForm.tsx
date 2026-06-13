// 内容包元数据表单：名称/描述/作者/语言/类型/状态/外部链接（受控写回）
import { Form, Input, Select } from 'antd'
import { useTranslation } from 'react-i18next'
import type { PackageFile, PackageMeta, PackageStatus, PackageType } from './types'

interface Props {
  pkg: PackageFile
  onChange: (pkg: PackageFile) => void
}

const TYPES: PackageType[] = ['investigators', 'player_cards', 'campaign']
const STATUSES: PackageStatus[] = ['draft', 'alpha', 'beta', 'complete', 'final']

export default function PackageMetaForm({ pkg, onChange }: Props) {
  const { t } = useTranslation()
  const meta = pkg.meta

  const set = <K extends keyof PackageMeta>(key: K, value: PackageMeta[K]) =>
    onChange({ ...pkg, meta: { ...meta, [key]: value } })

  const f = (k: string, d: string) => t(`contentPackage.editor.fields.${k}`, d)

  return (
    <Form layout="vertical" size="small" style={{ maxWidth: 560 }}>
      <Form.Item label={f('name', '名称')}>
        <Input value={meta.name} onChange={(e) => set('name', e.target.value)} />
      </Form.Item>
      <Form.Item label={f('description', '描述')}>
        <Input.TextArea
          value={meta.description}
          autoSize={{ minRows: 2, maxRows: 5 }}
          onChange={(e) => set('description', e.target.value)}
        />
      </Form.Item>
      <Form.Item label={f('author', '作者')}>
        <Input value={meta.author} onChange={(e) => set('author', e.target.value)} />
      </Form.Item>
      <Form.Item label={f('language', '语言')}>
        <Select
          value={meta.language}
          onChange={(v) => set('language', v)}
          options={[
            { value: 'zh', label: t('contentPackage.languages.zh', '中文') },
            { value: 'en', label: t('contentPackage.languages.en', '英文') },
          ]}
        />
      </Form.Item>
      <Form.Item label={f('types', '内容包类型')}>
        <Select
          mode="multiple"
          value={meta.types}
          onChange={(v) => set('types', v)}
          options={TYPES.map((ty) => ({
            value: ty,
            label: t(`contentPackage.packageTypes.${ty}`, ty),
          }))}
        />
      </Form.Item>
      <Form.Item label={f('status', '状态')}>
        <Select
          value={meta.status}
          onChange={(v) => set('status', v)}
          options={STATUSES.map((st) => ({
            value: st,
            label: t(`contentPackage.statusOptions.${st}`, st),
          }))}
        />
      </Form.Item>
      <Form.Item label={f('externalLink', '外部地址')}>
        <Input
          value={meta.external_link ?? ''}
          onChange={(e) => set('external_link', e.target.value)}
          placeholder={t('contentPackage.editor.editMeta.externalLinkPlaceholder', '可选')}
        />
      </Form.Item>
    </Form>
  )
}
