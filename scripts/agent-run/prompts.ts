/** Prompts handed to `claude -p`. Kept in one file so wording changes (retro D13) do not touch the flow. */
import type { ReviewFinding } from './schemas';
import type { TaskKind } from './spec';

export const REPORT_HEADING = '## Đề xuất cho môi trường';

/**
 * Where an agent reads and writes. `dir` is AGENT_TASK_DIR (plan.md, report.md); `ticket` is AGENT_TASK_FILE.
 * A one-file Ticket is read-only for agents: the runner copies plan.md and report.md into its sections.
 */
export interface TaskPaths {
  dir: string;
  ticket: string;
  oneFile: boolean;
}

const ONE_FILE_NOTE = (t: TaskPaths): string =>
  `The ticket file ${t.ticket} is read-only for you: its "## Yêu cầu" section is the spec and its "## Kế hoạch" section is the plan. Write only in ${t.dir}; the runner copies plan.md and report.md into the ticket.`;

export const plannerPrompt = (t: TaskPaths): string =>
  t.oneFile
    ? `Plan the ticket ${t.ticket} (use the plan-task skill). ${ONE_FILE_NOTE(t)} Write ${t.dir}/plan.md, or return need_info / blocked as the skill says. Final answer: only the JSON object.`
    : `Plan the task in ${t.dir} (use the plan-task skill). Write ${t.dir}/plan.md, or return need_info / blocked as the skill says. Final answer: only the JSON object.`;

export const implementerPrompt = (t: TaskPaths, resumed: boolean): string => {
  if (t.oneFile) {
    return resumed
      ? `You are RESUMING ticket ${t.ticket} in a fresh session: a person answered the open questions or approved the blocked items in the ticket, and earlier work may already be in the working tree. ${ONE_FILE_NOTE(t)} Read the ticket (including any answers), check what exists with Read/Glob/Grep, finish the remaining plan steps test-first, write ${t.dir}/report.md, and return the final JSON.`
      : `Implement ticket ${t.ticket}. ${ONE_FILE_NOTE(t)} Read the ticket first and follow your instructions; write ${t.dir}/report.md. Final answer: only the JSON object.`;
  }
  return resumed
    ? `You are RESUMING task ${t.dir} in a fresh session: a person answered the open questions or approved the blocked items in spec.md, and earlier work may already be in the working tree. Read spec.md (including any answers) and plan.md, check what exists with Read/Glob/Grep, finish the remaining plan steps test-first, write report.md, and return the final JSON.`
    : `Implement task ${t.dir}. Read spec.md and plan.md first and follow your instructions. Final answer: only the JSON object.`;
};

export const fixPrompt = (reason: string, details: string): string =>
  `${reason}\n\n${details}\n\nUse the mattpocock-skills:diagnosing-bugs skill, fix the cause (not the symptom), re-run the relevant checks, update report.md if the work changed, and return the final JSON again.`;

export const reviewerPrompt = (t: TaskPaths): string =>
  t.oneFile
    ? `Review the current branch against dev with the mattpocock-skills:code-review skill. Ticket: ${t.ticket} (its "## Yêu cầu" section is the spec, "## Kế hoạch" the plan; the implementer's report is ${t.dir}/report.md; the fixed point is dev). Final answer: only the JSON object.`
    : `Review the current branch against dev with the mattpocock-skills:code-review skill. Task directory: ${t.dir} (spec.md is the spec; the fixed point is dev). Final answer: only the JSON object.`;

// --- UI checks (D30). Deliberately minimal: step 8 tunes this against a real UI task. ---
const specAndPlan = (t: TaskPaths): string =>
  t.oneFile ? `the "## Yêu cầu" and "## Kế hoạch" sections of ${t.ticket}` : `${t.dir}/spec.md and plan.md`;

export const uiCheckPrompt = (t: TaskPaths, url: string, artifact: string): string =>
  `The dev server for this branch is running at ${url}. Using the browser tools, check the pages this task touches (see ${specAndPlan(t)}) with the mobile-native, break-ui and impeccable (audit) skills. Report only real defects as findings (severity blocker/major only when the acceptance criteria or usability on mobile is broken). Capture a fresh PNG screenshot using the browser screenshot tool at this exact absolute path: ${artifact}
UI_ARTIFACT=${artifact}
Return the dedicated UI schema: result, reason, findings, and evidence {url (actual checked route on this devserver origin), viewport {width,height}, state (checked UI state), actions (nonempty list of checks/actions), artifact (the exact screenshot path)}. Read the screenshot and report actual checks, never infer success from empty findings. If browser tools or saving the screenshot are unavailable return blocked, even with empty findings. Only write that screenshot; do not change source files. Final answer: only the JSON object.`;

export const retroPrompt = (t: TaskPaths, kind: TaskKind | null = null): string =>
  `/mattpocock-skills:retro\n\nReview THIS session (the work on task ${t.oneFile ? t.ticket : t.dir}); include the skills and agents used. Do not stop to present candidates interactively: append the candidate list, in severity order, as bullets under the heading "${REPORT_HEADING}" at the end of ${t.dir}/report.md (create the heading if missing). Each finding must include: evidence (file:line or command and its output), the proposed environment change, the exact file or guard to change, and how to verify the fix. Omit AI, model and tool names from any proposed commit, PR or report text. Touch no other file.${
    kind === 'ui'
      ? ` This was a UI task: after the retro, also run the learn-taste skill on this session and append what it would record as further bullets under the same heading (it must not write anywhere else).`
      : ''
  }`;

/** D12/skill table: after a stop in situation 7 or 8, the implementer session writes a handoff for whoever continues. */
export const handoffPrompt = (t: TaskPaths): string =>
  `/mattpocock-skills:handoff The next session continues task ${t.oneFile ? t.ticket : t.dir} by hand or in a fresh agent run: what is done, what still fails or is unfinished, what you tried.\n\nDo NOT write any file (writes are blocked in this phase). Reply with the complete handoff document as your final answer text; the runner saves it as handoff.md in the task directory.`;

export const retroNeedPrompt = (): string =>
  'You ran out of turns before finishing the retro. Without doing more work, say how many more turns you need to finish (turns_needed) and why (reason).';

export const prBodyPrompt = (args: {
  task: TaskPaths;
  branch: string;
  commitSubject: string;
  minorFindings: ReviewFinding[];
  bundleNote: string;
}): string =>
  [
    `Write the pull request body for branch ${args.branch} (title: "${args.commitSubject}") into the dev branch.`,
    `Use the mattpocock-skills:pr skill for ideas, but .github/pull_request_template.md wins: keep every heading of the template exactly, tick exactly one "## 1. Type" box, fill every field, write in Vietnamese like the template, and record the review result as "- [x] Code review: <result>" under "## 5. Verification".`,
    args.task.oneFile
      ? `Facts: ticket ${args.task.ticket} (spec, plan and results), diff via git diff dev...HEAD.`
      : `Facts: task spec ${args.task.dir}/spec.md, report ${args.task.dir}/report.md, diff via git diff dev...HEAD.`,
    args.minorFindings.length
      ? `Review left these non-blocking findings (mention under "## 6. Reviewer Notes"):\n${args.minorFindings.map((f) => `- [${f.severity}] ${f.file ?? ''} ${f.message}`).join('\n')}`
      : '',
    args.bundleNote,
    'Never mention AI tools, assistants or model names, and do not write the names of the agent configuration folder or the root guidance file; say "thư mục cấu hình agent" or "file hướng dẫn gốc" instead.',
    'Final answer: only the JSON object {"body": "..."}.',
  ]
    .filter(Boolean)
    .join('\n\n');

export const prBodyFixPrompt = (errors: string): string =>
  `The PR body failed validation:\n${errors}\nFix exactly these problems (keep template headings, tick exactly one type, no forbidden words) and return {"body": "..."} again.`;
