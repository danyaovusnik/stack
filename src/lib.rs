use std::alloc::{Layout, alloc, dealloc};
use std::ptr::{self, null_mut};

struct Node<T> {
    value: T,
    next: *mut Node<T>,
}

pub struct Stack<T> {
    head: *mut Node<T>,
    len: usize,
}

impl<T> Stack<T> {
    pub fn new() -> Self {
        Stack {
            head: null_mut(),
            len: 0,
        }
    }

    pub fn push(&mut self, value: T) {
        let layout = Layout::new::<Node<T>>();

        let ptr = unsafe { alloc(layout) };
        if ptr.is_null() {
            std::alloc::handle_alloc_error(layout);
        }

        let node = Node {
            value,
            next: self.head,
        };

        unsafe {
            ptr::write(ptr as *mut Node<T>, node);
        }

        self.head = ptr as *mut Node<T>;
        self.len += 1;
    }

    pub fn pop(&mut self) -> Option<T> {
        if self.head.is_null() {
            return None;
        }

        let layout = Layout::new::<Node<T>>();
        let old_head = self.head;

        unsafe {
            let value = ptr::read(&(*old_head).value);
            let next = (*old_head).next;

            dealloc(old_head as *mut u8, layout);

            self.head = next;
            self.len -= 1;
            Some(value)
        }
    }

    pub fn peek(&self) -> Option<&T> {
        if self.head.is_null() {
            return None;
        }

        unsafe { Some(&(*self.head).value) }
    }

    pub fn peek_mut(&mut self) -> Option<&mut T> {
        if self.head.is_null() {
            return None;
        }

        unsafe { Some(&mut (*self.head).value) }
    }

    pub fn len(&self) -> usize {
        self.len
    }

    pub fn is_empty(&self) -> bool {
        self.len == 0
    }
}

impl<T> Drop for Stack<T> {
    fn drop(&mut self) {
        let layout = Layout::new::<Node<T>>();
        let mut current = self.head;

        while !current.is_null() {
            unsafe {
                let next = (*current).next;
                ptr::drop_in_place(&mut (*current).value);
                dealloc(current as *mut u8, layout);
                current = next;
            }
        }

        self.head = null_mut();
        self.len = 0;
    }
}
