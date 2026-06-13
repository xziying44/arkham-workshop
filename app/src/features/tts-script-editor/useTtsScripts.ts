// 监听卡牌数据变化，debounce 调后端生成 GMNotes/LuaScript
import { useEffect, useRef, useState } from 'react'
import { generateTtsScripts } from '../../shared/api/tts'
import type { CardData } from '../../shared/store/workspace'

interface TtsScriptsState {
  gmnotes: string
  lua: string
  loading: boolean
  error: string | null
}

const EMPTY: TtsScriptsState = { gmnotes: '', lua: '', loading: false, error: null }

/** 卡牌数据变化时 debounce(300ms) 重新生成 TTS 脚本 */
export function useTtsScripts(card: CardData | null): TtsScriptsState {
  const [state, setState] = useState<TtsScriptsState>(EMPTY)
  // 用序列化的卡数据做依赖，避免对象引用变动导致的重复触发
  const key = card ? JSON.stringify(card) : ''
  const timer = useRef<ReturnType<typeof setTimeout> | null>(null)

  useEffect(() => {
    if (!card) {
      // 卡数据清空时需同步重置为初始态（与外部状态对齐，非级联渲染）
      // eslint-disable-next-line react-hooks/set-state-in-effect
      setState(EMPTY)
      return
    }
    if (timer.current) clearTimeout(timer.current)
    let cancelled = false
    timer.current = setTimeout(() => {
      // loading 置位放入 debounce 定时器（异步），避免在 effect 体内同步 setState
      setState((s) => ({ ...s, loading: true }))
      generateTtsScripts(card as Record<string, unknown>)
        .then((res) => {
          if (cancelled) return
          setState({ gmnotes: res.GMNotes, lua: res.LuaScript, loading: false, error: null })
        })
        .catch((e: unknown) => {
          if (cancelled) return
          setState({ gmnotes: '', lua: '', loading: false, error: e instanceof Error ? e.message : String(e) })
        })
    }, 300)
    return () => {
      cancelled = true
      if (timer.current) clearTimeout(timer.current)
    }
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [key])

  return state
}
