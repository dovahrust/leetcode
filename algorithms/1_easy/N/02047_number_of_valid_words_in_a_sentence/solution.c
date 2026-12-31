inline static bool is_lower(char b) {
    return b >= 'a' && b <= 'z';
}

inline static bool is_punctuation(char b) {
    return b == '.' || b == '!' || b == ',';
}

inline static bool is_valid_word(char *bytes) {
    const size_t len = strlen(bytes);

    if (len > 1 && !is_lower(bytes[0])) { return false; }

    if (!(is_lower(bytes[len - 1]) || is_punctuation(bytes[len - 1]))) {
        return false;
    }

    bool seen_hyphen = false;

    for (size_t i = 1; i < len - 1; i += 1) {
        if (is_lower(bytes[i])) { continue; }

        if (bytes[i] == '-') {
            if (seen_hyphen) { return false; }

            seen_hyphen = true;

            if (!is_lower(bytes[i - 1]) || !is_lower(bytes[i + 1])) {
                return false;
            }
        } else {
            return false;
        }
    }

    return true;
}

int countValidWords(char *sentence) {
    char *saveptr = NULL;
    int cnt = 0;

    for (
        char *tok = strtok_r(sentence, " ", &saveptr);
        tok != NULL;
        tok = strtok_r(NULL, " ", &saveptr)
    ) {
        if (is_valid_word(tok)) {
            cnt += 1;
        }
    }

    return cnt;
}
