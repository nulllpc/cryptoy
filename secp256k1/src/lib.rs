#![cfg_attr(not(test), no_std)]


#[derive(Debug)]
struct Fe {
    num: [u64; 4]
}

#[cfg(test)]
mod tests {
    use super::*;
   
    #[test]
    fn test_add() {
        let mut fe1 = Fe {
            num: [64, 123, 124124, 12312]
        };

        println!("{:?}", fe1)
    }
}