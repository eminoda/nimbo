export interface GitBranchInfo {
  currentBranch: string | null
  localBranches: string[]
  worktreeBranches: string[]
}

export interface GitBranchSummary {
  currentBranch: string | null
  hasLocalBranches: boolean
}
