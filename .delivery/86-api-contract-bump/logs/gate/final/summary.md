# Gate final

| Step | Status | Time | Log / note |
| --- | --- | --- | --- |
| lint | GREEN | 10.7 s | `C:/Users/SMD415~2/AppData/Local/Temp/delivering-tickets/86-api-contract-bump/final/lint.log` |
| typecheck | GREEN | 12.0 s | `C:/Users/SMD415~2/AppData/Local/Temp/delivering-tickets/86-api-contract-bump/final/typecheck.log` |
| tests | GREEN | 8.2 s | `C:/Users/SMD415~2/AppData/Local/Temp/delivering-tickets/86-api-contract-bump/final/tests.log` |
| e2e | RED | 49.3 s | `C:/Users/SMD415~2/AppData/Local/Temp/delivering-tickets/86-api-contract-bump/final/e2e.log` |
| cap:boundaries | GREEN | 1.9 s | `C:/Users/SMD415~2/AppData/Local/Temp/delivering-tickets/86-api-contract-bump/final/cap_boundaries.log` |
| script:docs | RED | 3.5 s | `C:/Users/SMD415~2/AppData/Local/Temp/delivering-tickets/86-api-contract-bump/final/script_docs.log` |
| scope | GREEN | 0 s | ok |
| ac-trace | GREEN | 0.2 s | `C:/Users/SMD415~2/AppData/Local/Temp/delivering-tickets/86-api-contract-bump/final/ac-trace.log` |
| script:build | GREEN | 19.8 s | `C:/Users/SMD415~2/AppData/Local/Temp/delivering-tickets/86-api-contract-bump/final/script_build.log` |
| script:tooling-lint | GREEN | 14.4 s | `C:/Users/SMD415~2/AppData/Local/Temp/delivering-tickets/86-api-contract-bump/final/script_tooling-lint.log` |
| script:tooling-tests | GREEN | 14.4 s | `C:/Users/SMD415~2/AppData/Local/Temp/delivering-tickets/86-api-contract-bump/final/script_tooling-tests.log` |

### e2e

```text
    Error: expect(locator).toBeVisible() failed
    Expected: visible
    Error: element(s) not found
    test-results\catalog-Catalog-browse-PLP-55267-he-URL-and-survive-a-reload-chromium\test-failed-1.png
    Error Context: test-results\catalog-Catalog-browse-PLP-55267-he-URL-and-survive-a-reload-chromium\error-context.md
    Error: expect(locator).toBeVisible() failed
    Expected: visible
    Error: element(s) not found
    test-results\catalog-Catalog-browse-PLP-13a66--links-into-a-Category-page-chromium\test-failed-1.png
    Error Context: test-results\catalog-Catalog-browse-PLP-13a66--links-into-a-Category-page-chromium\error-context.md
    Error: expect(locator).toBeVisible() failed
    Expected: visible
```
### script:docs

```text
[ELIFECYCLE] Command failed with exit code 1.
Documentation checks failed (34):
- test-results/catalog-Catalog-browse-PLP-13a66--links-into-a-Category-page-chromium/error-context.md: not formatted by Prettier
- test-results/catalog-Catalog-browse-PLP-55267-he-URL-and-survive-a-reload-chromium/error-context.md: not formatted by Prettier
- test-results/catalog-Catalog-browse-PLP-dfb40--and-going-back-restores-it-chromium/error-context.md: not formatted by Prettier
- test-results/catalog-Category-names-by--1e10e--and-keeps-slug-and-filters-chromium/error-context.md: not formatted by Prettier
- test-results/home-Homepage-smoke-header-3fbf3-reaches-the-product-listing-chromium/error-context.md: not formatted by Prettier
- test-results/home-Homepage-smoke-Khám-p-11a7a-g-process-with-the-keyboard-chromium/error-context.md: not formatted by Prettier
- test-results/home-Homepage-smoke-Mua-hà-1c6cc-ates-to-the-product-listing-chromium/error-context.md: not formatted by Prettier
- test-results/home-Homepage-smoke-render-5e445-both-ways-in-and-the-footer-chromium/error-context.md: not formatted by Prettier
- test-results/pdp-PDP-variant-selection--0d2c5--after-Color-Size-selection-chromium/error-context.md: not formatted by Prettier
- test-results/pdp-PDP-variant-selection--1254c-the-shared-image-BR-CAT-05--chromium/error-context.md: not formatted by Prettier
```

GATE RED
