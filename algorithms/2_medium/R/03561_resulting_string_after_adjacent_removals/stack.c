static inline bool are_consecutive(const char a, const char b) {
    return (
        a == b - 1 || 
        a == b + 1 || 
        (a == 'z' && b == 'a') ||
        (a == 'a' && b == 'z')
    );
}

char *resultingString(char *restrict s) {
    size_t stack_len = 0;
    const size_t len = strlen(s);

    for (size_t i = 0; i < len; i += 1) {
        if (stack_len > 0 && are_consecutive(s[stack_len - 1], s[i])) {
            stack_len -= 1;
        } else {
            s[stack_len] = s[i];
            stack_len += 1;
        }
    }

    s[stack_len] = '\0';
    return s;
}
