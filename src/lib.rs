//! A simple unbalanced binary search tree.

/// An unbalanced binary search tree storing values of type `T: Ord`.
///
/// Duplicates are **ignored**: inserting a value already present in the tree
/// is a no-op and `len` does not change. This keeps `contains` and `remove`
/// simple and predictable.
///
/// All operations are O(h) where `h` is the height of the tree. For a
/// balanced tree `h = O(log n)`; for a degenerate (e.g. fully sorted input)
/// tree `h = O(n)`.
pub struct BinarySearchTree<T: Ord> {
    root: Option<Box<Node<T>>>,
    len: usize,
}

struct Node<T: Ord> {
    value: T,
    left: Option<Box<Node<T>>>,
    right: Option<Box<Node<T>>>,
}

impl<T: Ord> BinarySearchTree<T> {
    /// Create a new, empty tree.
    ///
    /// Time complexity: **O(1)**.
    pub fn new() -> Self {
        BinarySearchTree { root: None, len: 0 }
    }

    /// Returns the number of distinct values stored in the tree.
    ///
    /// Time complexity: **O(1)**.
    pub fn len(&self) -> usize {
        self.len
    }

    /// Returns `true` if the tree contains no values.
    ///
    /// Time complexity: **O(1)**.
    pub fn is_empty(&self) -> bool {
        self.len == 0
    }

    /// Insert `value` into the tree.
    ///
    /// Duplicates are ignored: if an equal value is already present,
    /// the call is a no-op and `len` does not change.
    ///
    /// Time complexity: **O(h)** where `h` is the height of the tree
    /// (expected `O(log n)` on random input, worst case `O(n)`).
    pub fn insert(&mut self, value: T) {
        if Self::insert_node(&mut self.root, value) {
            self.len += 1;
        }
    }

    fn insert_node(slot: &mut Option<Box<Node<T>>>, value: T) -> bool {
        match slot {
            None => {
                *slot = Some(Box::new(Node {
                    value,
                    left: None,
                    right: None,
                }));
                true
            }
            Some(node) => match value.cmp(&node.value) {
                std::cmp::Ordering::Less => Self::insert_node(&mut node.left, value),
                std::cmp::Ordering::Greater => Self::insert_node(&mut node.right, value),
                std::cmp::Ordering::Equal => false,
            },
        }
    }

    /// Returns an iterator that yields references to the tree's values in
    /// ascending order.
    ///
    /// Time complexity: **O(n)** to traverse all values; each `next()` call
    /// is amortised **O(1)**. Uses **O(h)** auxiliary space for the
    /// traversal stack.
    pub fn in_order_iter(&self) -> InOrderIter<'_, T> {
        let mut iter = InOrderIter { stack: Vec::new() };
        iter.push_left_spine(self.root.as_deref());
        iter
    }

    /// Returns `true` if `value` is present in the tree.
    ///
    /// Time complexity: **O(h)** (expected `O(log n)`, worst case `O(n)`).
    pub fn contains(&self, value: &T) -> bool {
        let mut current = self.root.as_deref();
        while let Some(node) = current {
            match value.cmp(&node.value) {
                std::cmp::Ordering::Less => current = node.left.as_deref(),
                std::cmp::Ordering::Greater => current = node.right.as_deref(),
                std::cmp::Ordering::Equal => return true,
            }
        }
        false
    }
}

impl<T: Ord> Default for BinarySearchTree<T> {
    fn default() -> Self {
        Self::new()
    }
}

/// In-order iterator over `&T` values of a [`BinarySearchTree`].
pub struct InOrderIter<'a, T: Ord> {
    stack: Vec<&'a Node<T>>,
}

impl<'a, T: Ord> InOrderIter<'a, T> {
    fn push_left_spine(&mut self, mut current: Option<&'a Node<T>>) {
        while let Some(node) = current {
            self.stack.push(node);
            current = node.left.as_deref();
        }
    }
}

impl<'a, T: Ord> Iterator for InOrderIter<'a, T> {
    type Item = &'a T;

    fn next(&mut self) -> Option<Self::Item> {
        let node = self.stack.pop()?;
        self.push_left_spine(node.right.as_deref());
        Some(&node.value)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn new_tree_is_empty() {
        let tree: BinarySearchTree<i32> = BinarySearchTree::new();
        assert!(tree.is_empty());
        assert_eq!(tree.len(), 0);
    }

    #[test]
    fn insert_single_value_is_contained() {
        let mut tree = BinarySearchTree::new();
        tree.insert(42);
        assert!(tree.contains(&42));
        assert!(!tree.is_empty());
        assert_eq!(tree.len(), 1);
    }

    #[test]
    fn insert_multiple_values_updates_len() {
        let mut tree = BinarySearchTree::new();
        tree.insert(5);
        tree.insert(2);
        tree.insert(8);
        tree.insert(1);
        assert_eq!(tree.len(), 4);
        for v in [5, 2, 8, 1] {
            assert!(tree.contains(&v), "expected to contain {v}");
        }
    }

    #[test]
    fn contains_returns_false_for_missing_value() {
        let mut tree = BinarySearchTree::new();
        tree.insert(10);
        tree.insert(20);
        tree.insert(5);
        assert!(!tree.contains(&7));
        assert!(!tree.contains(&100));
        assert!(!tree.contains(&-1));
    }

    #[test]
    fn duplicate_inserts_are_ignored() {
        let mut tree = BinarySearchTree::new();
        tree.insert(7);
        tree.insert(7);
        tree.insert(7);
        assert_eq!(tree.len(), 1);
        assert!(tree.contains(&7));
    }

    #[test]
    fn in_order_iter_on_empty_tree_yields_nothing() {
        let tree: BinarySearchTree<i32> = BinarySearchTree::new();
        assert_eq!(tree.in_order_iter().count(), 0);
    }

    #[test]
    fn in_order_iter_yields_values_in_sorted_order() {
        let mut tree = BinarySearchTree::new();
        for v in [5, 2, 8, 1, 3, 7, 9, 4, 6] {
            tree.insert(v);
        }
        let collected: Vec<i32> = tree.in_order_iter().copied().collect();
        assert_eq!(collected, vec![1, 2, 3, 4, 5, 6, 7, 8, 9]);
    }
}
