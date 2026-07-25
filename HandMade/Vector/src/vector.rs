#[allow(dead_code)]
#[allow(unused_imports)]
#[allow(unused_variables)]
#[allow(unused)]
extern crate alloc;
use core::ptr;
use core::ops::{Deref, DerefMut};
use core::slice;
use alloc::alloc::{alloc, dealloc, Layout};

pub struct Vector<T> {
    ptr: *mut T,
    capacity: usize,
    size: usize,
}

impl<T> Vector<T> {
    pub fn new() -> Self {
        Self {
            ptr: ptr::null_mut(),
            capacity: 0,
            size: 0,
        }
    }
}

impl<T> Vector<T> {
    pub fn push(&mut self, val: T) {
        if self.size == self.capacity {
            let new_capacity = if self.capacity == 0 {1}
                               else {self.capacity * 2};

            let new_layout = Layout::array::<T>(new_capacity)
                                               .expect("Fail to create layout");
            let new_ptr = unsafe {
                alloc(new_layout) as *mut T
            };

            if self.capacity != 0 && !self.ptr.is_null() {
                
                unsafe {
                    ptr::copy_nonoverlapping(self.ptr, new_ptr, self.size);

                    let old_layout = Layout::array::<T>(self.capacity)
                        .expect("Layout error");

                    dealloc(self.ptr as *mut u8, old_layout);
                }
            }
            self.ptr = new_ptr;
            self.capacity = new_capacity;
        }

        unsafe {
            ptr::write(self.ptr.add(self.size), val);
        }
        self.size += 1;
        println!("Push success");
    }
}

impl<T> Drop for Vector<T> {
    fn drop(&mut self) {
        if !self.ptr.is_null()
        {
            for i in 0..self.size {
                unsafe {
                    ptr::drop_in_place(self.ptr.add(i));
                }
            }
            let layout = Layout::array::<T>(self.capacity)
                .expect("Fail to create Layout");
            unsafe {
                dealloc(self.ptr as *mut u8, layout);
            }
        }
        println!("Drop success");
    }
}

impl<T> Vector<T> {
    pub fn size(&self) -> usize {
        self.size
    }

    pub fn capacity(&self) -> usize {
        self.capacity
    }
}

impl<T> Deref for Vector<T> {
    type Target = [T];
    fn deref(&self) -> &Self::Target {
        unsafe {
            slice::from_raw_parts(self.ptr, self.size)
        }
    }
}

impl<T> DerefMut for Vector<T> {
    fn deref_mut(&mut self) -> &mut Self::Target {
        unsafe {
            slice::from_raw_parts_mut(self.ptr, self.size)
        }
    }
}

impl<T> Vector<T> {
    pub fn pop(&mut self) -> Option<T> {
        if self.size == 0 {return None;}

        unsafe {
            self.size -= 1;
            Some(ptr::read(self.ptr.add(self.size)))
        }
    }
}
