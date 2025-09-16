use std::ptr;

pub struct Queue<T> {
    head: Link<T>,
    tail: Link<T>,
}

type Link<T> = *mut Node<T>;

struct Node<T> {
    elem: T,
    next: Link<T>,
}



impl<T> Queue<T> {
    pub fn new() -> Self {
        Queue {
            head: ptr::null_mut(),
            tail: ptr::null_mut(),
        }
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
}
