// SPDX-License-Identifier: AGPL-3.0-or-later

#include "ptLong.h"
#include "codedefs.h"
#include "slout.h"
#include "pstr.h"

#include <cstdlib>
#include <cwchar>
#include <iostream>

int main()
{
    int failures = 0;

    const auto check = [&](bool passed, const char *name) {
        std::cout << (passed ? "[PASS] " : "[FAIL] ")
                  << name << '\n';

        if (!passed)
            ++failures;
    };

    wchar_t input[] = L"abcdefg";
    wchar_t insert[] = L"123";
    wchar_t empty[] = L"";
    wchar_t *result = nullptr;
    int length = 0;

    auto verify = [&](int status, const wchar_t *expected,
                      const char *name) {
        check(status == OKAY &&
                  result != nullptr &&
                  std::wcscmp(result, expected) == 0 &&
                  length == static_cast<int>(std::wcslen(expected)),
              name);

        std::free(result);
        result = nullptr;
        length = 0;
    };

    int status = pstrRemoveIndexBasedSubset_WithAllocation(
        input, 2, 4, &result, &length);
    verify(status, L"abfg", "Remove middle substring");

    status = pstrRemoveIndexBasedSubset_WithAllocation(
        input, 0, 6, &result, &length);
    verify(status, L"", "Remove entire string");

    status = pstrRemoveIndexBasedSubset_WithAllocation(
        input, 4, 2, &result, &length);
    check(status != OKAY &&
              result == nullptr && length == 0,
          "Reject reversed indices");

    status = pstrInsertIndexBasedSubset_WithAllocation(
        input, 3, insert, &result, &length);
    verify(status, L"abc123defg", "Insert in middle");

    status = pstrInsertIndexBasedSubset_WithAllocation(
        input, 0, insert, &result, &length);
    verify(status, L"123abcdefg", "Insert at beginning");

    status = pstrInsertIndexBasedSubset_WithAllocation(
        input, 99, insert, &result, &length);
    verify(status, L"abcdefg123", "Append beyond end");

    status = pstrInsertIndexBasedSubset_WithAllocation(
        empty, 0, insert, &result, &length);
    verify(status, L"123", "Insert into empty string");

    status = pstrInsertIndexBasedSubset_WithAllocation(
        input, -1, insert, &result, &length);
    check(status != OKAY &&
              result == nullptr && length == 0,
          "Reject negative index");

    status = pstrInsertIndexBasedSubset_WithAllocation(
        input, 3, empty, &result, &length);
    verify(status, input, "Insert empty string");

    status = pstrReallocAndAppendString_Wide(&result, input);
    check(status == OKAY && result != nullptr,
          "Allocate initial string");

    status = pstrReallocAndAppendString_Wide(&result, insert);
    check(status == OKAY && result != nullptr &&
              std::wcscmp(result, L"abcdefg123") == 0,
          "Append to allocated string");

    if (result != nullptr) {
        status = pstrReallocAndAppendString_Wide(&result, result);
        check(status == OKAY && result != nullptr &&
                  std::wcscmp(result, L"abcdefg123abcdefg123") == 0,
              "Safely append string to itself");
    }

    std::free(result);

    std::cout << "Failures: " << failures << '\n';

    return failures == 0 ? 0 : 1;
}
