pub fn slot_for(index: usize, count: usize) -> Option<usize> {
    if count == 0 {
        return None;
    }
    Some(index % count)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn no_proxy_file_means_no_slot() {
        assert_eq!(slot_for(0, 0), None);
        assert_eq!(slot_for(7, 0), None);
    }

    #[test]
    fn the_slot_wraps_back_to_the_first() {
        assert_eq!(slot_for(0, 3), Some(0));
        assert_eq!(slot_for(2, 3), Some(2));
        assert_eq!(slot_for(3, 3), Some(0));
        assert_eq!(slot_for(8, 3), Some(2));
    }
}
