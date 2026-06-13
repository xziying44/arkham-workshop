// 自动编号面板：配置（起始序号/无遭遇组位置/版权/底标）→ 生成方案预览 → 应用写回卡文件
import { useState } from 'react'
import { App as AntApp, Button, Flex, Form, Input, InputNumber, Select, Table, Typography } from 'antd'
import { useTranslation } from 'react-i18next'
import { applyCardNumbering, generateNumberingPlan } from '../../shared/api/package'
import type { NumberingPlanItem, PackageFile } from './types'

interface Props {
  pkg: PackageFile
  /** 应用后重载（卡文件已变更） */
  onApplied?: () => void
}

export default function NumberingPanel({ pkg, onApplied }: Props) {
  const { t } = useTranslation()
  const { message } = AntApp.useApp()
  const [position, setPosition] = useState<'before' | 'after'>('before')
  const [startNumber, setStartNumber] = useState(1)
  const [footerCopyright, setFooterCopyright] = useState('')
  const [footerIcon, setFooterIcon] = useState('')
  const [plan, setPlan] = useState<NumberingPlanItem[] | null>(null)
  const [busy, setBusy] = useState(false)

  const generate = async () => {
    if (!pkg.cards?.length) {
      message.warning(t('contentPackage.numbering.errors.generatePlanFailed', '内容包中没有卡牌').replace('{message}', '无卡牌'))
      return
    }
    setBusy(true)
    try {
      const res = await generateNumberingPlan(
        pkg.path,
        position,
        startNumber,
        footerCopyright,
        footerIcon,
      )
      setPlan(res.numbering_plan as unknown as NumberingPlanItem[])
      message.success(
        t('contentPackage.numbering.messages.planGenerateSuccess', '生成成功，共 {count} 张').replace(
          '{count}',
          String(res.numbering_plan.length),
        ),
      )
    } catch (e) {
      message.error(
        t('contentPackage.numbering.errors.generatePlanFailed', '生成失败: {message}').replace('{message}', String(e)),
      )
    } finally {
      setBusy(false)
    }
  }

  const apply = async () => {
    if (!plan?.length) {
      message.warning(t('contentPackage.numbering.errors.noPlanToApply', '请先生成方案'))
      return
    }
    setBusy(true)
    try {
      const res = await applyCardNumbering(plan as unknown as Record<string, unknown>[])
      message.success(
        t('contentPackage.numbering.messages.planApplySuccess', '应用成功，已更新 {count} 张').replace(
          '{count}',
          String(res.updated_count),
        ),
      )
      setPlan(null)
      onApplied?.()
    } catch (e) {
      message.error(
        t('contentPackage.numbering.errors.applyPlanFailed', '应用失败: {message}').replace('{message}', String(e)),
      )
    } finally {
      setBusy(false)
    }
  }

  const tb = (k: string, d: string) => t(`contentPackage.numbering.table.${k}`, d)

  return (
    <Flex vertical gap={16} style={{ height: '100%', overflow: 'auto' }}>
      <Form layout="inline" size="small">
        <Form.Item label={t('contentPackage.numbering.config.startNumber', '起始序号')}>
          <InputNumber min={1} value={startNumber} onChange={(v) => setStartNumber(v ?? 1)} />
        </Form.Item>
        <Form.Item label={t('contentPackage.numbering.config.noEncounterPosition', '无遭遇组位置')}>
          <Select
            value={position}
            style={{ width: 160 }}
            onChange={setPosition}
            options={[
              { value: 'before', label: t('contentPackage.numbering.config.positionBefore', '排在遭遇组之前') },
              { value: 'after', label: t('contentPackage.numbering.config.positionAfter', '排在遭遇组之后') },
            ]}
          />
        </Form.Item>
        <Form.Item label={t('contentPackage.numbering.config.footerCopyright', '版权')}>
          <Input value={footerCopyright} onChange={(e) => setFooterCopyright(e.target.value)} allowClear />
        </Form.Item>
        <Form.Item label={t('contentPackage.numbering.config.footerIcon', '底标图标')}>
          <Input value={footerIcon} onChange={(e) => setFooterIcon(e.target.value)} allowClear />
        </Form.Item>
      </Form>

      <Flex gap={8}>
        <Button type="primary" loading={busy} onClick={generate}>
          {t('contentPackage.numbering.actions.generatePlan', '生成编号方案')}
        </Button>
        <Button disabled={!plan?.length || busy} onClick={apply}>
          {t('contentPackage.numbering.actions.applyPlan', '应用方案')}
        </Button>
      </Flex>

      {plan && (
        <>
          <Typography.Text type="secondary" style={{ fontSize: 12 }}>
            {t('contentPackage.numbering.preview.totalCards', '总卡牌数')}: {plan.length}
          </Typography.Text>
          <Table
            size="small"
            rowKey="filename"
            dataSource={plan}
            pagination={false}
            scroll={{ y: 360 }}
            columns={[
              { title: tb('cardNumber', '序号'), dataIndex: 'card_number', width: 70 },
              { title: tb('name', '名称'), dataIndex: 'name' },
              { title: tb('type', '类型'), dataIndex: 'type', width: 90 },
              { title: tb('encounterGroup', '遭遇组'), dataIndex: 'encounter_group', width: 100 },
              { title: tb('encounterGroupNumber', '遭遇组编号'), dataIndex: 'encounter_group_number', width: 100 },
              { title: tb('quantity', '数量'), dataIndex: 'quantity', width: 60 },
            ]}
          />
        </>
      )}
    </Flex>
  )
}
