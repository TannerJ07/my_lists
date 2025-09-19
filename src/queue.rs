use std::{fmt::Debug, ptr};

pub struct Queue<T> {
    head: Link<T>,
    tail: Link<T>,
}

type Link<T> = *mut Node<T>;

struct Node<T> {
    elem: T,
    next: Link<T>,
}

pub struct IntoIter<T>(Queue<T>);

pub struct Iter<'a, T> {
    next: Option<&'a Node<T>>
}

pub struct IterMut<'a, T> {
    next: Option<&'a mut Node<T>>
}


impl<T> Queue<T> {
    pub fn new() -> Self {
        Queue {
            head: ptr::null_mut(),
            tail: ptr::null_mut(),
        }
    }
    pub fn is_empty(&self) -> bool {
        self.head.is_null()
    }
    pub fn push(&mut self, elem: T) {
        //make a tail
        //if head is none make it tail
        //connect any old tail to new tail
        //make old tail new tail
        let new_tail = Box::into_raw(Box::new(Node {
            elem,
            next: ptr::null_mut(),
        }));
        if self.head.is_null() {
            self.head = new_tail
        } else {
            unsafe { (*self.tail).next = new_tail }
        }
        self.tail = new_tail;
    }
    pub fn pop(&mut self) -> Option<T> {
        //check head
        //return none
        //move foward head
        //if no head remove tail
        if self.head.is_null() {
            None
        } else {
            let node = unsafe { Box::from_raw(self.head) };
            self.head = node.next;
            if self.head.is_null() {
                self.tail = ptr::null_mut();
            }
            Some(node.elem)
        }
    }
    pub fn peek(&self) -> Option<&T> {
        if self.head.is_null() {
            None
        } else {
            unsafe { Some(&(*self.head).elem) }
        }
    }
    pub fn peek_mut(&mut self) -> Option<&mut T> {
        if self.head.is_null() {
            None
        } else {
            unsafe { Some(&mut (*self.head).elem) }
        }
    }
    pub fn iter_mut(&mut self) -> IterMut<'_, T> {
        IterMut { next: unsafe{self.head.as_mut() }}
    }
    pub fn iter(&self) -> Iter<'_, T> {
        Iter{ next: unsafe{self.head.as_ref() }}
    }
    pub fn append(&mut self, other: &mut Queue<T>) {
        unsafe{(*self.tail).next = other.head}
        other.head = ptr::null_mut();
        other.tail = ptr::null_mut();
    }
}

impl<T> Iterator for IntoIter<T> {
    type Item = T;
    fn next(&mut self) -> Option<Self::Item> {
        self.0.pop()
    }
}
impl<T> IntoIterator for Queue<T> {
    type Item = T;
    type IntoIter = IntoIter<T>;
    fn into_iter(self) -> Self::IntoIter {
        IntoIter(self)
    }
}
impl<'a, T> Iterator for Iter<'a, T> {
    type Item = &'a T;
    fn next(&mut self) -> Option<Self::Item> {
        self.next.map(|node| {
            self.next=unsafe{node.next.as_ref()};
            &node.elem
        })
    }
}
impl<'a, T> IntoIterator for &'a Queue<T> {
    type Item = &'a T;
    type IntoIter = Iter<'a, T>;
    fn into_iter(self) -> Self::IntoIter {
        Iter{next: unsafe{self.head.as_ref()}}
    }
}
impl<'a, T> Iterator for IterMut<'a, T> {
    type Item = &'a mut T;
    fn next(&mut self) -> Option<Self::Item> {
        self.next.take().map(|node| {
            self.next=unsafe{node.next.as_mut()};
            &mut node.elem
        })
    }
}
impl<'a, T> IntoIterator for &'a mut Queue<T> {
    type Item = &'a mut T;
    type IntoIter = IterMut<'a, T>;
    fn into_iter(self) -> Self::IntoIter {
        IterMut{next: unsafe{self.head.as_mut()}}
    }
}

impl<T> Drop for Queue<T> {
    fn drop(&mut self) {
        //self.tail = ptr::null_mut();
        //you can keep the pointer if you are dropping the queue anyway
        let mut head = self.head;
        while !head.is_null() {
            head = unsafe{Box::from_raw(head).next}
        }
    }
}

impl<T> FromIterator<T> for Queue<T> {
    fn from_iter<I: IntoIterator<Item = T>>(iter: I) -> Self {
        let mut stack = Queue::new();
        stack.extend(iter);
        stack
    }
}

impl<T: PartialEq> PartialEq for Queue<T> {
    fn eq(&self, other: &Self) -> bool {
        self.iter().eq(other.iter())
    }
}

impl<T: Eq> Eq for Queue<T> {}

impl<T: Debug> Debug for Queue<T> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_list().entries(self).finish()
    }
}

impl<T: Clone> Clone for Queue<T> {
    fn clone(&self) -> Self {
        Queue::from_iter(self.iter().cloned())
    }
}

impl<T> Extend<T> for Queue<T> {
    fn extend<I: IntoIterator<Item = T>>(&mut self, iter: I) {
        iter.into_iter().for_each(|elem|self.push(elem));
    }
}

impl<T> Default for Queue<T> {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn basics() {
        let mut queue = Queue::new();
        queue.push(1);
        queue.push(2);
        assert_eq!(queue.pop(), Some(1));
        queue.push(3);
        assert_eq!(queue.pop(), Some(2));
        assert_eq!(queue.pop(), Some(3));
        assert_eq!(queue.pop(), None);
    }
    #[test]
    fn peek() {
        let mut queue = Queue::new();
        queue.push(1);
        assert_eq!(queue.peek(),Some(&1));
        *queue.peek_mut().unwrap() = 2;
        assert_eq!(queue.peek(),Some(&2));
    }
    #[test]
    fn iters() {
        let mut queue = Queue::new();
        queue.push(1);
        queue.push(2);
        for n in queue.iter_mut(){
            *n *= 10;
        }
        assert_eq!(queue.pop(),Some(10));
        let mut iter = queue.iter();
        assert_eq!(iter.next(),Some(&20));
        assert_eq!(iter.next(),None);
        let mut iter = queue.into_iter();
        assert_eq!(iter.next(),Some(20));
        assert_eq!(iter.next(),None);
    }
    #[test]
    fn from_iter() {
        let mut queue = Queue::new();
        queue.push(1);
        queue.push(2);
        queue.push(3);
        assert_eq!(queue, [1,2,3].into_iter().collect());
        assert_eq!(format!("{queue:?}"),"[1, 2, 3]");
    }
    #[test]
    fn eq() {
        let mut a: Queue<_> = [1,2,3].into_iter().collect();
        let mut b: Queue<_> = [1,2].into_iter().collect();
        assert_ne!(a,b);
        b.push(3);
        assert_eq!(a,b);
        a.pop();
        assert_ne!(a,b);
    }
    #[test]
    fn append() {
        let mut a: Queue<_> = [1,2,3].into_iter().collect();
        let mut b: Queue<_> = [4,5,6].into_iter().collect();
        a.append(&mut b);
        assert_eq!(a,[1,2,3,4,5,6].into_iter().collect());
        assert!(b.is_empty());
    }
}
