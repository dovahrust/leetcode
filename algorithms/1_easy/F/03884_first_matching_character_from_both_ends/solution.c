int firstMatchingIndex(const char *restrict s) {
    if (s == NULL || s[0] == '\0') { return -1; }

    size_t lo = 0;
    size_t hi = strlen(s) - 1;

    while (lo <= hi) {
        if (s[lo] == s[hi]) { return (int)lo; }

        lo += 1;
        hi -= 1;
    }

    return -1;
}
