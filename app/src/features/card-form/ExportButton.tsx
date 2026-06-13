// 单卡出血导出：参数弹窗（持久化到配置）+ export_card 命令（对等旧高级导出设置）
import { useState } from 'react'
import { App as AntApp, Button, Form, InputNumber, Modal, Select, Slider } from 'antd'
import { ExportOutlined } from '@ant-design/icons'
import { useTranslation } from 'react-i18next'
import { exportCard } from '../../shared/api/card'
import { getConfig, setConfig } from '../../shared/api/config'
import { useWorkspaceStore } from '../../shared/store/workspace'

/** 默认导出参数（与旧前端默认一致：镜像出血/裁剪/2mm/300dpi） */
const DEFAULT_PARAMS = {
  format: 'PNG',
  quality: 95,
  size: '63.5mm × 88.9mm (2.5″ × 3.5″)',
  dpi: 300,
  bleed: 2,
  bleed_mode: '裁剪',
  bleed_model: '镜像出血',
  saturation: 1.0,
  brightness: 1.0,
  gamma: 1.0,
}

const SIZE_OPTIONS = [
  '61mm × 88mm',
  '61.5mm × 88mm',
  '62mm × 88mm',
  '63.5mm × 88.9mm (2.5″ × 3.5″)',
].map((v) => ({ value: v, label: v }))

export default function ExportButton() {
  const { t } = useTranslation()
  const { message } = AntApp.useApp()
  const currentPath = useWorkspaceStore((s) => s.currentPath)
  const [open, setOpen] = useState(false)
  const [exporting, setExporting] = useState(false)
  const [params, setParams] = useState<Record<string, unknown>>({ ...DEFAULT_PARAMS })

  if (!currentPath) return null

  const openModal = async () => {
    // 高级导出参数持久化在系统配置（对等旧 FileTreePanel 行为）
    try {
      const config = await getConfig()
      const saved = config.export_params as Record<string, unknown> | undefined
      setParams({ ...DEFAULT_PARAMS, ...saved })
    } catch {
      setParams({ ...DEFAULT_PARAMS })
    }
    setOpen(true)
  }

  const doExport = async () => {
    setExporting(true)
    try {
      // 持久化参数（失败不阻断导出）
      try {
        const config = await getConfig()
        await setConfig({ ...config, export_params: params })
      } catch {
        /* 配置保存失败忽略 */
      }
      const filename = currentPath.split('/').pop()!.replace(/\.card$/, '')
      const saved = await exportCard(currentPath, filename, params)
      message.success(
        `${t('workspaceMain.messages.exportSuccess', '导出成功')}: ${saved.join(', ')}`,
      )
      setOpen(false)
    } catch (e) {
      message.error(`${t('workspaceMain.messages.exportFailed', '导出失败')}: ${e}`)
    } finally {
      setExporting(false)
    }
  }

  const set = (key: string, value: unknown) => setParams((p) => ({ ...p, [key]: value }))
  const adv = (key: string, fallback: string) =>
    t(`workspaceMain.advancedExport.${key}`, fallback)

  return (
    <>
      <Button size="small" icon={<ExportOutlined />} onClick={openModal}>
        {t('cardEditor.panel.exportImage', '导出图片')}
      </Button>
      <Modal
        open={open}
        title={adv('title', '高级导出设置')}
        okText={t('cardEditor.panel.exportImage', '导出图片')}
        confirmLoading={exporting}
        onOk={doExport}
        onCancel={() => setOpen(false)}
        width={460}
      >
        <Form layout="horizontal" size="small" labelCol={{ flex: '90px' }}>
          <Form.Item label={adv('format.label', '导出格式')}>
            <Select
              value={params.format as string}
              options={['PNG', 'JPG'].map((v) => ({ value: v, label: v }))}
              onChange={(v) => set('format', v)}
            />
          </Form.Item>
          {params.format === 'JPG' && (
            <Form.Item label={adv('quality.label', '图片质量')}>
              <InputNumber
                value={params.quality as number}
                min={1}
                max={100}
                style={{ width: '100%' }}
                onChange={(v) => set('quality', v ?? 95)}
              />
            </Form.Item>
          )}
          <Form.Item label={adv('size.label', '导出尺寸')}>
            <Select
              value={params.size as string}
              options={SIZE_OPTIONS}
              onChange={(v) => set('size', v)}
            />
          </Form.Item>
          <Form.Item label={adv('dpi.label', 'DPI设置')}>
            <Select
              value={params.dpi as number}
              options={[300, 600, 1200].map((v) => ({ value: v, label: `${v} DPI` }))}
              onChange={(v) => set('dpi', v)}
            />
          </Form.Item>
          <Form.Item label={adv('bleed.label', '出血规格')}>
            <Select
              value={params.bleed as number}
              options={[
                { value: 0, label: adv('bleed.none', '0mm（无出血）') },
                { value: 2, label: adv('bleed.standard', '2mm（标准出血）') },
                { value: 3, label: adv('bleed.enhanced', '3mm（加强出血）') },
              ]}
              onChange={(v) => set('bleed', v)}
            />
          </Form.Item>
          <Form.Item label={adv('bleedMode.label', '出血模式')}>
            <Select
              value={params.bleed_mode as string}
              options={[
                { value: '裁剪', label: adv('bleedMode.crop', '裁剪（保持比例）') },
                { value: '拉伸', label: adv('bleedMode.stretch', '拉伸（填满尺寸）') },
              ]}
              onChange={(v) => set('bleed_mode', v)}
            />
          </Form.Item>
          <Form.Item label={adv('bleedModel.label', '出血模型')}>
            <Select
              value={params.bleed_model as string}
              options={[
                { value: '镜像出血', label: adv('bleedModel.mirror', '镜像出血（速度快）') },
                {
                  value: 'LaMa模型出血',
                  label: adv('bleedModel.lama', 'LaMa模型出血（暂未接入）'),
                  disabled: true,
                },
              ]}
              onChange={(v) => set('bleed_model', v)}
            />
          </Form.Item>
          {(['saturation', 'brightness', 'gamma'] as const).map((key) => (
            <Form.Item key={key} label={adv(`${key}.label`, key)}>
              <Slider
                value={params[key] as number}
                min={0.2}
                max={2}
                step={0.05}
                onChange={(v) => set(key, v)}
              />
            </Form.Item>
          ))}
        </Form>
      </Modal>
    </>
  )
}
