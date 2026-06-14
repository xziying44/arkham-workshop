// TTS 脚本 Tab：按当前面卡型渲染可见配置段，根级写入 tts_config
import { useEffect } from 'react'
import { Empty } from 'antd'
import { useWorkspaceStore } from '../../shared/store/workspace'
import type { CardData } from '../../shared/store/workspace'
import { getTtsConfig, patchTtsConfig, randomScriptId, type LocationCfg, type TtsConfig } from './ttsConfig'
import { visibleSections, type SectionKey } from './ttsSections'
import ScriptIdField from './sections/ScriptIdField'
import GameStartToggles from './sections/GameStartToggles'
import BasicNotice from './sections/BasicNotice'
import EntryTokensEditor from './sections/EntryTokensEditor'
import InvestigatorAttributes from './sections/InvestigatorAttributes'
import ExtraTokenSelect from './sections/ExtraTokenSelect'
import PhaseButtonsEditor from './sections/PhaseButtonsEditor'
import SignatureCardsEditor from './sections/SignatureCardsEditor'
import SealEditor from './sections/SealEditor'
import LocationIconsEditor from './sections/LocationIconsEditor'
import BindCardSection from './sections/BindCardSection'
import UpgradePanel from './sections/UpgradePanel'
import GmNotesPreview from './sections/GmNotesPreview'
import { useTranslation } from 'react-i18next'

/** 取当前编辑面的数据对象（双面卡背面取 back） */
function currentSideData(card: CardData, side: 'front' | 'back'): CardData {
  if (side === 'back') return (card.back as CardData) ?? card
  return card
}

export default function TtsScriptTab() {
  const { t } = useTranslation()
  const cardData = useWorkspaceStore((s) => s.cardData)
  const currentPath = useWorkspaceStore((s) => s.currentPath)
  const currentSide = useWorkspaceStore((s) => s.currentSide)
  const previewBoxPosition = useWorkspaceStore((s) => s.previewBoxPosition)
  const updateCard = useWorkspaceStore((s) => s.updateCard)

  // 进入卡牌（切换 currentPath）时，若脚本ID为空且非绑定派生卡，自动生成一个，免去手动点「随机」
  useEffect(() => {
    if (!cardData) return
    const cfg = getTtsConfig(cardData)
    if (cfg.script_id) return
    // 定制卡/小卡绑定后脚本ID派生自绑定目标，不自动生成
    if (cfg.custom?.bind?.path || cfg.mini?.bind?.path) return
    updateCard({ tts_config: patchTtsConfig(cfg, { script_id: randomScriptId() }) })
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [currentPath])

  if (!cardData) return <Empty description={t('ttsScriptEditor.title', '📢 TTS脚本')} />

  const side = currentSideData(cardData, currentSide)
  const cardType = String(side.type ?? cardData.type ?? '')
  const config = getTtsConfig(cardData)
  const sections = visibleSections(cardType)

  const patch = (p: Partial<TtsConfig>) => updateCard({ tts_config: patchTtsConfig(config, p) })

  // 地点配置键：单面用 location；双面按当前面用 locationFront/locationBack
  const isDoubleSided = cardData.version === '2.0'
  const locKey: 'location' | 'locationFront' | 'locationBack' = !isDoubleSided
    ? 'location'
    : currentSide === 'back'
      ? 'locationBack'
      : 'locationFront'
  const otherLocKey: 'locationFront' | 'locationBack' =
    locKey === 'locationBack' ? 'locationFront' : 'locationBack'

  const investigator = config.investigator ?? {}
  const bound = (kind: 'custom' | 'mini') => Boolean(config[kind]?.bind?.path)

  const render = (key: SectionKey) => {
    switch (key) {
      case 'scriptId':
        return (
          <ScriptIdField
            key={key}
            value={config.script_id ?? ''}
            lockedHint={
              bound('custom')
                ? t('ttsScriptEditor.custom.bind.infoBound', '')
                : bound('mini')
                  ? t('ttsScriptEditor.mini.bind.infoBound', '')
                  : undefined
            }
            onChange={(v) => patch({ script_id: v })}
          />
        )
      case 'gameStart':
        return <GameStartToggles key={key} value={config.gameStart ?? {}} onChange={(v) => patch({ gameStart: v })} />
      case 'entryTokens':
        return <EntryTokensEditor key={key} value={config.entryTokens ?? []} onChange={(v) => patch({ entryTokens: v })} />
      case 'investigator':
        return (
          <div key={key}>
            <InvestigatorAttributes value={investigator} onChange={(v) => patch({ investigator: v })} />
            <ExtraTokenSelect value={investigator} onChange={(v) => patch({ investigator: v })} />
            <PhaseButtonsEditor
              enabled={Boolean(config.enablePhaseButtons)}
              buttons={config.phaseButtonConfig?.buttons ?? []}
              onEnabledChange={(v) => patch({ enablePhaseButtons: v })}
              onButtonsChange={(b) => patch({ phaseButtonConfig: { buttons: b } })}
            />
            <SignatureCardsEditor value={config.signatures ?? []} onChange={(v) => patch({ signatures: v })} />
          </div>
        )
      case 'location':
        return (
          <LocationIconsEditor
            key={key}
            cfg={config[locKey] as LocationCfg | undefined}
            sideIcon={String(side.location_icon ?? '')}
            sideLinks={Array.isArray(side.location_link) ? (side.location_link as unknown[]).map(String) : []}
            isDoubleSided={isDoubleSided}
            onChange={(cfg) => patch({ [locKey]: cfg } as Partial<TtsConfig>)}
            onApplyOtherSide={() => patch({ [otherLocKey]: config[locKey] } as Partial<TtsConfig>)}
          />
        )
      case 'seal':
        return <SealEditor key={key} value={config.seal ?? { enabled: false }} onChange={(v) => patch({ seal: v })} />
      case 'customBind':
        return <BindCardSection key={key} kind="custom" path={config.custom?.bind?.path ?? ''} onChange={(p) => patch({ custom: { bind: { path: p } } })} />
      case 'miniBind':
        return <BindCardSection key={key} kind="mini" path={config.mini?.bind?.path ?? ''} onChange={(p) => patch({ mini: { bind: { path: p } } })} />
      case 'upgradeAuto':
        return (
          <UpgradePanel
            key={key}
            coordinates={config.upgrade?.coordinates ?? []}
            boxPosition={previewBoxPosition}
            onChange={(coords) => patch({ upgrade: { coordinates: coords } })}
          />
        )
      case 'basicNotice':
        return <BasicNotice key={key} />
      case 'preview':
        return <GmNotesPreview key={key} card={cardData} />
      default:
        return null
    }
  }

  return <div>{sections.map(render)}</div>
}
