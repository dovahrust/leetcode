bool canFormArray(int *arr, int arr_len, int **pieces, int pieces_len, int *pieces_cols_data) {
    int i = 0;

    while (i < arr_len) {
        for (int j = 0; j < pieces_len; j += 1) {
            if (pieces[j][0] == arr[i]) {
                const int pj_len = pieces_cols_data[j];

                if (arr_len - i < pj_len) { return false; }

                for (int k = 0; k < pj_len; k += 1) {
                    if (arr[i + k] != pieces[j][k]) {
                        return false;
                    }
                }

                i += pj_len;

                goto continue_main_loop;
            }
        }

        return false;

    continue_main_loop:
        continue;
    }

    return true;
}
