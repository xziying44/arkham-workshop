// 最近项目数据逻辑
import { useEffect, useState } from 'react'
import {
  clearRecentProjects,
  getRecentProjects,
  removeRecentProject,
} from '../../shared/api/directory'

export function useRecentProjects() {
  const [recent, setRecent] = useState<string[]>([])

  useEffect(() => {
    getRecentProjects()
      .then(setRecent)
      .catch(() => setRecent([]))
  }, [])

  const remove = async (dir: string) => {
    setRecent(await removeRecentProject(dir))
  }

  const clear = async () => {
    await clearRecentProjects()
    setRecent([])
  }

  return { recent, remove, clear }
}
