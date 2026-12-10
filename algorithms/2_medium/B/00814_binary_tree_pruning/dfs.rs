// Definition for a binary tree node.
// #[derive(Debug, PartialEq, Eq)]
// pub struct TreeNode {
//   pub val: i32,
//   pub left: Option<Rc<RefCell<TreeNode>>>,
//   pub right: Option<Rc<RefCell<TreeNode>>>,
// }
// 
// impl TreeNode {
//   #[inline]
//   pub fn new(val: i32) -> Self {
//     TreeNode {
//       val,
//       left: None,
//       right: None
//     }
//   }
// }
use std::rc::Rc;
use std::cell::RefCell;
impl Solution {
    fn dfs(curr_opt_rc: Option<Rc<RefCell<TreeNode>>>) -> Option<Rc<RefCell<TreeNode>>> {
        let curr_rc = curr_opt_rc?;
        let mut curr = curr_rc.borrow_mut();
        let left = Self::dfs(curr.left.take());
        let right = Self::dfs(curr.right.take());

        if left.is_none() && right.is_none() && curr.val == 0 {
            return None;
        }

        curr.left = left;
        curr.right = right;
        drop(curr);
        
        Some(curr_rc)
    }

    pub fn prune_tree(root: Option<Rc<RefCell<TreeNode>>>) -> Option<Rc<RefCell<TreeNode>>> {
        Self::dfs(root)
    }
}
