import type { ExamType, GroupType, PracticeSessionItem } from '@/types'
import { GROUP_TYPE_LABELS } from '@/types'

export type CetPartKey = 'writing' | 'listening' | 'reading' | 'translation'

export interface CetPrintOptions {
  includeAnswerLines: boolean
  includeListeningStems: boolean
  pageBreakByPart: boolean
  includeAnswersInReport: boolean
  includePracticeProgress?: boolean
}

export interface CetSectionNode {
  key: string
  sectionLabel: string // e.g. "Section A", "Section B", "Section C", or ""
  subLabel: string // e.g. "短篇新闻" / "选词填空"
  directions: string | null
  items: PracticeSessionItem[]
}

export interface CetPartNode {
  key: CetPartKey
  roman: string // "Part I", "Part II", ...
  englishTitle: string // "Writing", "Listening Comprehension", ...
  chineseTitle: string // "写作", "听力理解", ...
  suggestedMinutes: number
  sections: CetSectionNode[]
  items: PracticeSessionItem[]
}

export function getPartKeyForGroup(groupType: GroupType): CetPartKey {
  switch (groupType) {
    case 'writing':
      return 'writing'
    case 'listening':
      return 'listening'
    case 'banked_cloze':
    case 'long_reading':
    case 'careful_reading':
      return 'reading'
    case 'translation':
      return 'translation'
  }
}

export function getSectionMeta(item: PracticeSessionItem): {
  key: string
  sectionLabel: string
  subLabel: string
} {
  switch (item.group_type) {
    case 'writing':
      return { key: 'writing', sectionLabel: '', subLabel: '写作' }
    case 'translation':
      return { key: 'translation', sectionLabel: '', subLabel: '翻译' }
    case 'banked_cloze':
      return { key: 'reading_a', sectionLabel: 'Section A', subLabel: '选词填空' }
    case 'long_reading':
      return { key: 'reading_b', sectionLabel: 'Section B', subLabel: '长篇阅读' }
    case 'careful_reading':
      return { key: 'reading_c', sectionLabel: 'Section C', subLabel: '仔细阅读' }
    case 'listening': {
      const sk = (item.section_key || '').toLowerCase()
      if (sk === 'listening_a') {
        return {
          key: 'listening_a',
          sectionLabel: 'Section A',
          subLabel: item.sub_category || (item.exam_type === 'cet4' ? '短篇新闻' : '长对话'),
        }
      }
      if (sk === 'listening_b') {
        return {
          key: 'listening_b',
          sectionLabel: 'Section B',
          subLabel: item.sub_category || (item.exam_type === 'cet4' ? '长对话' : '听力篇章'),
        }
      }
      return {
        key: 'listening_c',
        sectionLabel: 'Section C',
        subLabel: item.sub_category || (item.exam_type === 'cet4' ? '听力篇章' : '讲座/讲话'),
      }
    }
  }
}

export function formatQuestionRange(item: PracticeSessionItem): string {
  if (item.group_type === 'writing') return '写作'
  if (item.group_type === 'translation') return '翻译'
  const nums = item.questions
    .map((q) => q.display_no ?? q.default_no ?? q.order_in_group)
    .filter((n): n is number => n != null)
  if (nums.length === 0) return `${item.questions.length} 题`
  if (nums.length === 1) return `Q${nums[0]}`
  return `Q${nums[0]}–${nums[nums.length - 1]}`
}

export function formatGroupNavTitle(item: PracticeSessionItem, indexInSection: number): string {
  if (item.group_type === 'writing') return '作文题目'
  if (item.group_type === 'translation') return '汉译英段落'
  if (item.group_type === 'banked_cloze') return '选词填空'
  if (item.group_type === 'long_reading') {
    return item.title ? `长篇阅读 · ${item.title}` : '长篇阅读匹配'
  }
  if (item.group_type === 'careful_reading') {
    const label = item.content?.passage_label || `Passage ${indexInSection === 0 ? 'One' : 'Two'}`
    return `仔细阅读 · ${label}`
  }
  const cat = item.sub_category || GROUP_TYPE_LABELS[item.group_type]
  return `${cat} ${indexInSection + 1}`
}

/**
 * Organizes paper/session items into authentic CET Part -> Section -> Group hierarchy
 * while strictly preserving the paper's continuous order.
 */
export function buildCetHierarchy(
  items: PracticeSessionItem[],
  examType: ExamType,
): CetPartNode[] {
  const partMeta: Record<
    CetPartKey,
    { roman: string; englishTitle: string; chineseTitle: string; suggestedMinutes: number }
  > = {
    writing: {
      roman: 'Part I',
      englishTitle: 'Writing',
      chineseTitle: '写作',
      suggestedMinutes: 30,
    },
    listening: {
      roman: 'Part II',
      englishTitle: 'Listening Comprehension',
      chineseTitle: '听力理解',
      suggestedMinutes: examType === 'cet6' ? 30 : 25,
    },
    reading: {
      roman: 'Part III',
      englishTitle: 'Reading Comprehension',
      chineseTitle: '阅读理解',
      suggestedMinutes: 40,
    },
    translation: {
      roman: 'Part IV',
      englishTitle: 'Translation',
      chineseTitle: '翻译',
      suggestedMinutes: 30,
    },
  }

  const parts: CetPartNode[] = []

  for (const item of items) {
    const partKey = getPartKeyForGroup(item.group_type)
    const secMeta = getSectionMeta(item)

    let currentPart = parts[parts.length - 1]
    if (!currentPart || currentPart.key !== partKey) {
      const meta = partMeta[partKey]
      currentPart = {
        key: partKey,
        roman: meta.roman,
        englishTitle: meta.englishTitle,
        chineseTitle: meta.chineseTitle,
        suggestedMinutes: meta.suggestedMinutes,
        sections: [],
        items: [],
      }
      parts.push(currentPart)
    }

    currentPart.items.push(item)

    let currentSection = currentPart.sections[currentPart.sections.length - 1]
    if (!currentSection || currentSection.key !== secMeta.key) {
      currentSection = {
        key: secMeta.key,
        sectionLabel: secMeta.sectionLabel,
        subLabel: secMeta.subLabel,
        directions: item.directions || null,
        items: [],
      }
      currentPart.sections.push(currentSection)
    } else if (!currentSection.directions && item.directions) {
      currentSection.directions = item.directions
    }

    currentSection.items.push(item)
  }

  return parts
}

/**
 * Triggers native high-definition vector PDF export via browser print stylesheet,
 * automatically setting document.title so the default saved PDF filename matches the paper title.
 */
export function triggerVectorPdfExport(paperTitle: string) {
  const prevTitle = document.title
  const cleanTitle = paperTitle.replace(/[\\/:*?"<>|]/g, '_').trim() || 'CET-Exam-Paper'
  document.title = cleanTitle

  // Temporarily strip `dark` class so Chromium's print engine (including @page margins)
  // never inherits `color-scheme: dark` or dark-mode Element Plus surface tokens.
  const rootEl = document.documentElement
  const wasDark = rootEl.classList.contains('dark')
  if (wasDark) {
    rootEl.classList.remove('dark')
  }

  let restored = false
  const restore = () => {
    if (restored) return
    restored = true
    document.title = prevTitle
    if (wasDark) {
      rootEl.classList.add('dark')
    }
    window.removeEventListener('afterprint', restore)
  }
  window.addEventListener('afterprint', restore)
  window.print()

  // Fallback restore in case afterprint doesn't fire in some environments
  setTimeout(restore, 4000)
}
