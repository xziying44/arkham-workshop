// 遭遇组选择：聚焦时懒加载工作区遭遇组列表（对等旧 FormField encounter-group-select）
import { useRef, useState } from 'react'
import { App as AntApp, Select } from 'antd'
import { useTranslation } from 'react-i18next'
import { getEncounterGroups } from '../../../shared/api/config'

interface Props {
  value: string | null
  onChange: (value: string | null) => void
}

export default function EncounterGroupSelect({ value, onChange }: Props) {
  const { t } = useTranslation()
  const { message } = AntApp.useApp()
  const [options, setOptions] = useState<{ label: string; value: string }[]>([])
  const [loading, setLoading] = useState(false)
  const loadedRef = useRef(false)

  const load = async () => {
    if (loadedRef.current || loading) return
    setLoading(true)
    try {
      const groups = await getEncounterGroups()
      setOptions(groups.map((g) => ({ label: g, value: g })))
      loadedRef.current = true
    } catch {
      message.error(t('cardEditor.field.loadEncounterGroupsFailed', '加载遭遇组列表失败'))
    } finally {
      setLoading(false)
    }
  }

  return (
    <Select
      value={value || null}
      options={options}
      loading={loading}
      allowClear
      showSearch
      style={{ width: '100%' }}
      onFocus={load}
      onChange={(v) => onChange(v ?? null)}
    />
  )
}
