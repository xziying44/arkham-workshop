// 卡牌标签编辑：permanent/exceptional/myriad/exile 四开关 + 预览（对等旧 CardTagsEditor.vue）
import { Card, Form, Space, Switch, Tag, Typography } from 'antd'
import { useTranslation } from 'react-i18next'
import FieldHelp from '../../../shared/ui/FieldHelp'

// type 而非 interface：保留隐式索引签名以便直接并入 CardData patch
export type CardTags = {
  permanent: boolean
  exceptional: boolean
  myriad: boolean
  exile: boolean
}

interface Props {
  data: Record<string, unknown>
  onChange: (tags: CardTags) => void
}

const TAG_KEYS = ['permanent', 'exceptional', 'myriad', 'exile'] as const
const TAG_COLORS: Record<(typeof TAG_KEYS)[number], string> = {
  permanent: 'blue',
  exceptional: 'gold',
  myriad: 'green',
  exile: 'red',
}

export default function CardTagsEditor({ data, onChange }: Props) {
  const { t } = useTranslation()
  const tags: CardTags = {
    permanent: Boolean(data.permanent),
    exceptional: Boolean(data.exceptional),
    myriad: Boolean(data.myriad),
    exile: Boolean(data.exile),
  }
  const active = TAG_KEYS.filter((k) => tags[k])

  return (
    <Card
      size="small"
      title={
        <FieldHelp
          label={t('cardEditor.tags.title', '卡牌标签')}
          help={t('cardEditor.tags.description', '为卡牌设置特殊属性标签')}
        />
      }
      style={{ marginTop: 12 }}
    >
      <Form layout="horizontal" size="small" labelCol={{ flex: '90px' }}>
        {TAG_KEYS.map((key) => (
          <Form.Item
            key={key}
            label={
              <FieldHelp
                label={t(`cardEditor.tags.${key}.label`, key)}
                help={t(`cardEditor.tags.${key}.description`, '')}
              />
            }
            style={{ marginBottom: 14 }}
          >
            <Switch
              checked={tags[key]}
              onChange={(v) => onChange({ ...tags, [key]: v })}
            />
          </Form.Item>
        ))}
      </Form>
      {active.length > 0 && (
        <div style={{ borderTop: '1px solid var(--ak-border-subtle)', paddingTop: 8 }}>
          <Typography.Text type="secondary" style={{ fontSize: 12, marginRight: 8 }}>
            {t('cardEditor.tags.preview', '标签预览')}
          </Typography.Text>
          <Space size={4}>
            {active.map((k) => (
              <Tag key={k} color={TAG_COLORS[k]}>
                {t(`cardEditor.tags.${k}.name`, k)}
              </Tag>
            ))}
          </Space>
        </div>
      )}
    </Card>
  )
}
