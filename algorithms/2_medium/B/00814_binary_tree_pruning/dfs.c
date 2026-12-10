/**
 * Definition for a binary tree node.
 * struct TreeNode {
 *     int val;
 *     struct TreeNode *left;
 *     struct TreeNode *right;
 * };
 */

static struct TreeNode *dfs(struct TreeNode *curr) {
    if (curr == NULL) { return NULL; }

    struct TreeNode *left = dfs(curr->left);
    struct TreeNode *right = dfs(curr->right);

    if (left == NULL && right == NULL && curr->val == 0) {
        free(curr);
        return NULL;
    }

    curr->left = left;
    curr->right = right;

    return curr;
}

struct TreeNode *pruneTree(struct TreeNode *root) {
    return dfs(root);
}
