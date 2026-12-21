char *clearDigits(char *s) {
    const size_t len = strlen(s);
    size_t stack_len = 0;

    for (size_t i = 0; i < len; i += 1) {
        if (
            stack_len == 0 ||
            (s[stack_len - 1] >= '0' && s[stack_len - 1] <= '9') ||
            (!(s[i] >= '0' && s[i] <= '9'))
        ) {
            s[stack_len] = s[i];
            stack_len += 1;
        } else {
            stack_len -= 1;
        }
    }

    s[stack_len] = '\0';
    return s;
}
