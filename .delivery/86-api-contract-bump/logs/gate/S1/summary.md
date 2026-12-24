# Gate S1

| Step | Status | Time | Log / note |
| --- | --- | --- | --- |
| lint | GREEN | 9.4 s | `C:/Users/SMD415~2/AppData/Local/Temp/delivering-tickets/86-api-contract-bump/S1/lint.log` |
| tests | GREEN | 6.9 s | `C:/Users/SMD415~2/AppData/Local/Temp/delivering-tickets/86-api-contract-bump/S1/tests.log` |
| e2e | RED | 27.2 s | `C:/Users/SMD415~2/AppData/Local/Temp/delivering-tickets/86-api-contract-bump/S1/e2e.log` |
| cap:boundaries | GREEN | 2.0 s | `C:/Users/SMD415~2/AppData/Local/Temp/delivering-tickets/86-api-contract-bump/S1/cap_boundaries.log` |
| scope | GREEN | 0 s | ok |

### e2e

```text
    Error: expect(page).toHaveURL(expected) failed
    Expected pattern: /\/products/
    Received string:  "http://127.0.0.1:3000/vi/home"
        10 × locator resolved to <html lang="vi" data-home-scene="on" class="be_vietnam_pro_21ec877f-module__cNsEpW__variable light lenis nprogress-busy">…</html>
           - unexpected value "http://127.0.0.1:3000/vi/home"
    test-results\home-Homepage-smoke-header-3fbf3-reaches-the-product-listing-chromium\test-failed-1.png
    Error Context: test-results\home-Homepage-smoke-header-3fbf3-reaches-the-product-listing-chromium\error-context.md
    Error: expect(page).toHaveURL(expected) failed
    Expected pattern: /\/search\?q=Running(%20|\+)Shoe$/
    Received string:  "http://127.0.0.1:3000/vi/home"
        11 × locator resolved to <html lang="vi" data-home-scene="on" class="be_vietnam_pro_21ec877f-module__cNsEpW__variable light lenis">…</html>
           - unexpected value "http://127.0.0.1:3000/vi/home"
```

GATE RED
