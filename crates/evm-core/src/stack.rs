use crate::errors::EvmError;
use primitive_types::U256;

pub const MAX_HEIGHT: usize = 1024;

pub struct Stack {
    data: Vec<U256>,
}

impl Stack {
    pub fn new() -> Self {
        Stack { data: Vec::with_capacity(MAX_HEIGHT) }
    }

    pub fn push(&mut self, value: U256) -> Result<(), EvmError> {
        if self.data.len() >= MAX_HEIGHT {
            return Err(EvmError::StackOverflow);
        }
        
        self.data.push(value);
        Ok(())
    }

    pub fn pop(&mut self) -> Result<U256, EvmError> {
        self.data.pop().ok_or(EvmError::StackUnderflow)
    }

    pub fn pop_n(&mut self, n: usize) -> Result<Vec<U256>, EvmError> {
        if self.data.len() < n {
            return Err(EvmError::StackUnderflow);
        }
        if n == 0 {
            return Ok(Vec::new());
        }

        let mut result = Vec::with_capacity(n);

        for _ in 0..n {
            result.push(self.pop()?);
        }
        Ok(result)
    }

    pub fn peek_top(&self) -> Result<&U256, EvmError> {
        self.data.last().ok_or(EvmError::StackUnderflow)
    }

    pub fn peek_n(&self, num: usize) -> Result<Vec<U256>, EvmError> {
        let len = self.data.len();
        if len < num {
            return Err(EvmError::StackUnderflow);
        }
        
        let mut result = Vec::with_capacity(num);
        for i in 0..num {
            // Traverse backwards from the top
            result.push(self.data[len - 1 - i]);
        }
        Ok(result)
    }

    pub fn swap(&mut self, position: usize) -> Result<(), EvmError> {
        let len = self.data.len();
        if len <= position {
            return Err(EvmError::StackUnderflow);
        }

        let head = len - 1;
        let i = head - position;
        self.data.swap(head, i);
        Ok(())
    }

    pub fn dup(&mut self, position: usize) -> Result<(), EvmError> {
        let len = self.data.len();
        if len < position {
            return Err(EvmError::StackUnderflow);
        }
        if len >= MAX_HEIGHT {
            return Err(EvmError::StackOverflow);
        }

        let i = len - position;
        let val = self.data[i];
        self.data.push(val);
        Ok(())
    }

    pub fn exchange(&mut self, swap1: usize, swap2: usize) -> Result<(), EvmError> {
        let len = self.data.len();
        // Stack underflow check
        if len <= swap1 || len <= swap2 {
            return Err(EvmError::StackUnderflow);
        }

        let head = len - 1;
        self.data.swap(head - swap1, head - swap2);
        Ok(())
    }

    pub fn get_stack(&self) -> Vec<U256> {
        self.data.clone()
    }

    pub fn length(&self) -> usize {
        self.data.len()
    }

    pub fn is_empty(&self) -> bool {
        self.data.is_empty()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_push_pop() {
        let mut stack = Stack::new();
        stack.push(U256::from(10)).unwrap();
        stack.push(U256::from(20)).unwrap();
        
        assert_eq!(stack.length(), 2);
        assert_eq!(stack.pop().unwrap(), U256::from(20));
        assert_eq!(stack.pop().unwrap(), U256::from(10));
        assert!(stack.is_empty());
    }

    #[test]
    fn test_pop_underflow() {
        let mut stack = Stack::new();
        let result = stack.pop();
        assert!(matches!(result, Err(EvmError::StackUnderflow)));
    }

    #[test]
    fn test_push_overflow() {
        let mut stack = Stack::new();
        for i in 0..MAX_HEIGHT {
            stack.push(U256::from(i)).unwrap();
        }
        let result = stack.push(U256::from(1025));
        assert!(matches!(result, Err(EvmError::StackOverflow)));
    }

    #[test]
    fn test_pop_n() {
        let mut stack = Stack::new();
        stack.push(U256::from(1)).unwrap();
        stack.push(U256::from(2)).unwrap();
        stack.push(U256::from(3)).unwrap();

        let popped = stack.pop_n(2).unwrap();
        assert_eq!(popped, vec![U256::from(3), U256::from(2)]);
        assert_eq!(stack.length(), 1);
    }

    #[test]
    fn test_peek() {
        let mut stack = Stack::new();
        stack.push(U256::from(1)).unwrap();
        stack.push(U256::from(2)).unwrap();

        assert_eq!(*stack.peek_top().unwrap(), U256::from(2));
        assert_eq!(stack.peek_n(2).unwrap(), vec![U256::from(2), U256::from(1)]);
    }

    #[test]
    fn test_swap() {
        let mut stack = Stack::new();
        stack.push(U256::from(1)).unwrap();
        stack.push(U256::from(2)).unwrap();
        stack.push(U256::from(3)).unwrap();

        // Swap top (3) with one 2 positions down (1)
        stack.swap(2).unwrap();
        
        assert_eq!(stack.pop().unwrap(), U256::from(1));
        assert_eq!(stack.pop().unwrap(), U256::from(2));
        assert_eq!(stack.pop().unwrap(), U256::from(3));
    }

    #[test]
    fn test_dup() {
        let mut stack = Stack::new();
        stack.push(U256::from(1)).unwrap();
        stack.push(U256::from(2)).unwrap();

        // Duplicate the item 2 positions down (which is 1)
        stack.dup(2).unwrap();
        
        assert_eq!(stack.length(), 3);
        assert_eq!(stack.pop().unwrap(), U256::from(1)); // New top
        assert_eq!(stack.pop().unwrap(), U256::from(2));
        assert_eq!(stack.pop().unwrap(), U256::from(1));
    }

    #[test]
    fn test_exchange() {
        let mut stack = Stack::new();
        stack.push(U256::from(1)).unwrap(); // index 0
        stack.push(U256::from(2)).unwrap(); // index 1
        stack.push(U256::from(3)).unwrap(); // index 2 (top)

        // swap1 = 1 (item 2), swap2 = 2 (item 1)
        stack.exchange(1, 2).unwrap();

        assert_eq!(stack.pop().unwrap(), U256::from(3)); // Top remains
        assert_eq!(stack.pop().unwrap(), U256::from(1)); // Swapped
        assert_eq!(stack.pop().unwrap(), U256::from(2)); // Swapped
    }
}
