// Definition for singly-linked list.
// #[derive(PartialEq, Eq, Clone, Debug)]
// pub struct ListNode {
//   pub val: i32,
//   pub next: Option<Box<ListNode>>
// }
// 
// impl ListNode {
//   #[inline]
//   fn new(val: i32) -> Self {
//     ListNode {
//       next: None,
//       val
//     }
//   }
// }
impl Solution {
    pub fn reverse_even_length_groups(mut head_opt: Option<Box<ListNode>>) -> Option<Box<ListNode>> {
        let mut dummy = ListNode::new(0);
        let mut prev = &mut dummy;
        let mut max_group_len = 0;

        while head_opt.is_some() {
            max_group_len += 1;

            let mut group_rev_head: Option<Box<ListNode>> = None;
            let mut group_len = 0;
            for _ in 0..max_group_len {
                if let Some(mut node) = head_opt {
                    group_len += 1;
                    head_opt = node.next.take();
                    node.next = group_rev_head;
                    group_rev_head = Some(node);
                } else {
                    break;
                }
            }

            if (group_len & 1) == 0 {
                prev.next = group_rev_head;
            } else {
                let mut group_head: Option<Box<ListNode>> = None;
                while let Some(mut node) = group_rev_head {
                    group_rev_head = node.next.take();
                    node.next = group_head;
                    group_head = Some(node);
                }
                prev.next = group_head;
            }

            while prev.next.is_some() {
                prev = prev.next.as_mut().unwrap();
            }
        }

        dummy.next.take()
    }
}
