import { shallowRef } from 'vue'
import type { ProjectBookmark } from '@/types/project'

interface ActivePointerDrag {
  pointerId: number
  projectId: string
  startX: number
  startY: number
  listBounds: { left: number; right: number; top: number; bottom: number }
  projectCenters: Array<{ projectId: string; centerY: number }>
  moved: boolean
}

interface DropPosition {
  projectId: string
  side: 'before' | 'after'
}

export function useProjectReorder(
  getProjects: () => ProjectBookmark[],
  onReorder: (projectOrder: string[]) => void,
) {
  const draggingProjectId = shallowRef<string>()
  const pressedProjectId = shallowRef<string>()
  const dragOffsetY = shallowRef(0)
  const dropPosition = shallowRef<DropPosition>()
  let activeDrag: ActivePointerDrag | undefined
  let suppressNextClick = false

  function findDropPosition(event: PointerEvent, draggedProjectId: string): DropPosition | undefined {
    const drag = activeDrag
    if (!drag || event.clientX < drag.listBounds.left || event.clientX > drag.listBounds.right
      || event.clientY < drag.listBounds.top || event.clientY > drag.listBounds.bottom) return undefined

    const targets = drag.projectCenters.filter(({ projectId }) => projectId !== draggedProjectId)
    if (targets.length === 0) return undefined
    const target = targets.reduce((closest, item) =>
      Math.abs(item.centerY - event.clientY) < Math.abs(closest.centerY - event.clientY) ? item : closest,
    )
    return {
      projectId: target.projectId,
      side: event.clientY < target.centerY ? 'before' : 'after',
    }
  }

  function startDrag(event: PointerEvent, projectId: string) {
    if (event.button !== 0 || getProjects().length < 2) return
    const list = (event.currentTarget as HTMLElement).closest('nav')
    if (!list) return
    const listRect = list.getBoundingClientRect()
    const projectCenters = Array.from(list.querySelectorAll<HTMLElement>('[data-project-id]'))
      .map((item) => {
        const rect = item.getBoundingClientRect()
        return { projectId: item.dataset.projectId ?? '', centerY: rect.top + rect.height / 2 }
      })
      .filter((item) => item.projectId)
    activeDrag = {
      pointerId: event.pointerId,
      projectId,
      startX: event.clientX,
      startY: event.clientY,
      listBounds: { left: listRect.left, right: listRect.right, top: listRect.top, bottom: listRect.bottom },
      projectCenters,
      moved: false,
    }
    pressedProjectId.value = projectId
    ;(event.currentTarget as HTMLElement).setPointerCapture(event.pointerId)
  }

  function moveDrag(event: PointerEvent) {
    if (!activeDrag || activeDrag.pointerId !== event.pointerId) return
    dragOffsetY.value = event.clientY - activeDrag.startY
    if (!activeDrag.moved && Math.hypot(event.clientX - activeDrag.startX, event.clientY - activeDrag.startY) < 6) return

    activeDrag.moved = true
    draggingProjectId.value = activeDrag.projectId
    dropPosition.value = findDropPosition(event, activeDrag.projectId)
  }

  function endDrag(event: PointerEvent) {
    if (!activeDrag || activeDrag.pointerId !== event.pointerId) return
    const drag = activeDrag
    dragOffsetY.value = event.clientY - drag.startY
    const position = findDropPosition(event, drag.projectId) ?? dropPosition.value
    if (drag.moved && position) {
      const orderedIds = getProjects().map((project) => project.id)
      const from = orderedIds.indexOf(drag.projectId)
      const targetIndex = orderedIds.indexOf(position.projectId)
      if (from >= 0 && targetIndex >= 0) {
        const [moved] = orderedIds.splice(from, 1)
        const adjustedTarget = targetIndex - (from < targetIndex ? 1 : 0)
        const insertionIndex = adjustedTarget + (position.side === 'after' ? 1 : 0)
        orderedIds.splice(insertionIndex, 0, moved)
        if (orderedIds.some((id, index) => id !== getProjects()[index]?.id)) onReorder(orderedIds)
      }
    }

    const element = event.currentTarget as HTMLElement
    if (element.hasPointerCapture(event.pointerId)) element.releasePointerCapture(event.pointerId)
    suppressNextClick = drag.moved
    activeDrag = undefined
    pressedProjectId.value = undefined
    dragOffsetY.value = 0
    draggingProjectId.value = undefined
    dropPosition.value = undefined
    if (suppressNextClick) window.setTimeout(() => { suppressNextClick = false }, 0)
  }

  function cancelDrag(event: PointerEvent) {
    if (!activeDrag || activeDrag.pointerId !== event.pointerId) return
    activeDrag = undefined
    pressedProjectId.value = undefined
    dragOffsetY.value = 0
    draggingProjectId.value = undefined
    dropPosition.value = undefined
  }

  function handleClick(event: MouseEvent) {
    if (!suppressNextClick) return false
    event.preventDefault()
    event.stopPropagation()
    suppressNextClick = false
    return true
  }

  function getOrderedIdsForDrop(draggedProjectId: string, position: DropPosition) {
    const orderedIds = getProjects().map((project) => project.id)
    const from = orderedIds.indexOf(draggedProjectId)
    const targetIndex = orderedIds.indexOf(position.projectId)
    if (from < 0 || targetIndex < 0) return orderedIds

    const [moved] = orderedIds.splice(from, 1)
    const adjustedTarget = targetIndex - (from < targetIndex ? 1 : 0)
    orderedIds.splice(adjustedTarget + (position.side === 'after' ? 1 : 0), 0, moved)
    return orderedIds
  }

  function tileStyle(projectId: string, index: number) {
    const drag = activeDrag
    if (!drag || !drag.moved) return undefined
    if (projectId === drag.projectId) {
      if (dropPosition.value) {
        const orderedIds = getOrderedIdsForDrop(drag.projectId, dropPosition.value)
        const slotIndex = orderedIds.indexOf(drag.projectId)
        return { transform: `translate3d(0, ${(slotIndex - index) * 44 - 4}px, 0) scale(1.06)` }
      }
      return { transform: `translate3d(0, ${dragOffsetY.value - 4}px, 0) scale(1.06)` }
    }
    if (!dropPosition.value) return undefined
    const orderedIds = getOrderedIdsForDrop(drag.projectId, dropPosition.value)
    const nextIndex = orderedIds.indexOf(projectId)
    const offset = (nextIndex - index) * 44
    return offset === 0 ? undefined : { transform: `translate3d(0, ${offset}px, 0)` }
  }

  return {
    draggingProjectId,
    pressedProjectId,
    dragOffsetY,
    dropPosition,
    tileStyle,
    startDrag,
    moveDrag,
    endDrag,
    cancelDrag,
    handleClick,
  }
}
