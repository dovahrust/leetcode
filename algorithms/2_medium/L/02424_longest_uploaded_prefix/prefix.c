typedef struct {
    size_t idx;
    bool seen[];    
} LUPrefix;


LUPrefix *lUPrefixCreate(int n) {
    LUPrefix *obj = calloc(1, sizeof(*obj) + (size_t)(n + 2) * sizeof(bool));
    assert(obj != NULL);
    return obj;
}

void lUPrefixUpload(LUPrefix *obj, int video) {
    obj->seen[video] = true;

    while (obj->seen[obj->idx + 1]) {
        obj->idx += 1;
    }
}

int lUPrefixLongest(LUPrefix *obj) {
    return (int)obj->idx;
}

void lUPrefixFree(LUPrefix *obj) {
    free(obj);
}

/**
 * Your LUPrefix struct will be instantiated and called as such:
 * LUPrefix* obj = lUPrefixCreate(n);
 * lUPrefixUpload(obj, video);
 
 * int param_2 = lUPrefixLongest(obj);
 
 * lUPrefixFree(obj);
*/
