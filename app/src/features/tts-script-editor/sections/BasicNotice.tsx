// 基础配置说明：仅含基础 TTS 配置的卡型显示的提示文案
import { Alert } from 'antd'
import { useTranslation } from 'react-i18next'

export default function BasicNotice() {
  const { t } = useTranslation()
  return (
    <Alert
      type="info"
      showIcon
      message={t('ttsScriptEditor.basicConfig.title', 'ℹ️ 基础配置')}
      description={t(
        'ttsScriptEditor.basicConfig.description',
        '此卡牌类型仅支持基础的TTS脚本配置。脚本ID用于在Tabletop Simulator中唯一标识此卡牌。',
      )}
      style={{ marginBottom: 12 }}
    />
  )
}
