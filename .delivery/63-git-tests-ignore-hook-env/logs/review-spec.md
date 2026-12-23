# Review Spec — 63 (mode main, lượt 1; base HEAD d73be5d)

Nguồn: spec, plan, `review-spec.diff` (ticket chỉ đổi test, dùng chung diff Standards), `review-test-titles.txt`, `check-ac-trace` OK.

| AC   | Assertion                                                                       | Kết quả mong đợi                                                                                                | Quan sát thế nào                                                                  |
| ---- | ------------------------------------------------------------------------------- | --------------------------------------------------------------------------------------------------------------- | --------------------------------------------------------------------------------- |
| AC01 | `testkit.test.ts:52`; `:59-61`                                                  | không helper: `user.name` lọt vào repo mồi; có helper: repo mồi giữ nguyên log và config, commit nằm ở repo tạm | git thật dưới `GIT_DIR` trỏ repo mồi                                              |
| AC01 | `evidence/…/logs/ac01-repro.md`                                                 | lệnh tái hiện của ticket xanh, repo thật không đổi                                                              | so `git config --local --list`, `git branch`, `git worktree list`, HEAD trước/sau |
| AC02 | `evidence/…/logs/ac02-worktree-push.md`                                         | push từ worktree qua pre-commit và pre-push, exit 0, không `--no-verify`                                        | push thật sang repo bare cục bộ                                                   |
| AC03 | `testkit.test.ts:75`; rà `grep -rn "'git'" scripts .claude --include=*.test.ts` | chỉ biến `GIT_*` bị bỏ; hai test tạo repo tạm đều dùng helper                                                   | `toEqual` trên env; grep chỉ ra `checkout.test.ts`, `agent-guard.test.ts`         |
| AC04 | gate verify                                                                     | lint, typecheck, test xanh; thêm `pnpm test` 702/702                                                            | summary gate                                                                      |

Không có finding. Ghi chú: `run-hook.test.ts` chạy hook trên repo thật với `process.env`, không tạo repo tạm, nên ngoài AC03 (report mục 5). `realRunner` runtime không đổi, đúng Solution của ticket (spec Q3).
