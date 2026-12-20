bool isPrefixString(const char *s, char **words, const int word_len) {
    if (s == NULL || s[0] == '\0') { return true; }

    const char *it = s;

    for (int i = 0; i < word_len; i += 1) {
        for (size_t j = 0; words[i][j] != '\0'; j += 1) {
            if (*it != words[i][j]) {
                return false;
            }

            it += 1;
        }

        if (*it == '\0') {  return true; }
    }

    return false;
}
