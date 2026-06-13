// 游戏开始位置：入场自动放置 / 入场加入手牌
import { Form, Switch } from 'antd'
import { useTranslation } from 'react-i18next'

interface GameStart {
  startsInPlay?: boolean
  startsInHand?: boolean
}

interface Props {
  value: GameStart
  onChange: (value: GameStart) => void
}

export default function GameStartToggles({ value, onChange }: Props) {
  const { t } = useTranslation()
  return (
    <Form layout="horizontal" size="small" labelCol={{ flex: '140px' }}>
      <Form.Item label={t('ttsScriptEditor.gameStart.startsInPlay', '入场时自动放置')} style={{ marginBottom: 8 }}>
        <Switch
          checked={Boolean(value.startsInPlay)}
          onChange={(v) => onChange({ ...value, startsInPlay: v })}
        />
      </Form.Item>
      <Form.Item label={t('ttsScriptEditor.gameStart.startsInHand', '入场时加入手牌')} style={{ marginBottom: 8 }}>
        <Switch
          checked={Boolean(value.startsInHand)}
          onChange={(v) => onChange({ ...value, startsInHand: v })}
        />
      </Form.Item>
    </Form>
  )
}
