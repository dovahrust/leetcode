bool makeEqual(char **words, int words_len_i32) {
    const size_t words_len = (size_t)words_len_i32;
    size_t freqs[256] = { 0 };

    for (size_t i = 0; i < words_len; i += 1) {
        for (const char *w = words[i]; *w != '\0'; w += 1) {
            freqs[(uint8_t)(*w)] += 1;
        }
    }

    for (size_t i = 0; i < 256; i += 1) {
        if (freqs[i] != 0 && freqs[i] % words_len != 0) {
            return false;
        }
    }

    return true;
}
