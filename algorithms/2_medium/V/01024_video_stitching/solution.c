static int cmp(const void *a_ptr, const void *b_ptr) {
    const int *a = *(const int**)a_ptr;
    const int *b = *(const int**)b_ptr;

    return (a[0] > b[0]) - (a[0] < b[0]);
}

int videoStitching(int **clips, const int len, int *clips_cols_data, const int time) {
    qsort(clips, (size_t)len, sizeof(*clips), cmp);

    int ps = -1;
    int pe = 0;
    int cnt = 0;

    for (int i = 0; i < len; i += 1) {
        const int s = clips[i][0];
        const int e = clips[i][1];

        if (s > pe) { return -1;  }

        if (s <= ps) {
            pe = MAX(pe, e);
        } else if (e >= pe) {
            ps = pe;
            pe = e;
            cnt += 1;
        }

        if (pe >= time) { return cnt; }
    }

    return -1;
}
