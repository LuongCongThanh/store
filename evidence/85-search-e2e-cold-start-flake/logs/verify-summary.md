# Gate verify

| Step           | Status | Time   | Log / note                                                                         |
| -------------- | ------ | ------ | ---------------------------------------------------------------------------------- |
| lint           | GREEN  | 5.8 s  | `/tmp/delivering-tickets/85-search-e2e-cold-start-flake/verify/lint.log`           |
| typecheck      | GREEN  | 5.5 s  | `/tmp/delivering-tickets/85-search-e2e-cold-start-flake/verify/typecheck.log`      |
| tests          | GREEN  | 2.2 s  | `/tmp/delivering-tickets/85-search-e2e-cold-start-flake/verify/tests.log`          |
| e2e            | GREEN  | 16.8 s | `/tmp/delivering-tickets/85-search-e2e-cold-start-flake/verify/e2e.log`            |
| e2e            | SKIP   | — s    | changed specs not run, pass them with --specs: e2e/support/warm-routes.test.ts     |
| cap:boundaries | GREEN  | 1.4 s  | `/tmp/delivering-tickets/85-search-e2e-cold-start-flake/verify/cap_boundaries.log` |
| script:docs    | GREEN  | 3.0 s  | `/tmp/delivering-tickets/85-search-e2e-cold-start-flake/verify/script_docs.log`    |
| scope          | GREEN  | 0 s    | ok                                                                                 |
| ac-trace       | GREEN  | 0.0 s  | `/tmp/delivering-tickets/85-search-e2e-cold-start-flake/verify/ac-trace.log`       |

GATE GREEN
