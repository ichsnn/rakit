use rakit_core::LogBuffer;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn log_buffer_drops_oldest_line_when_full() {
        let mut buf = LogBuffer::new(2);
        buf.push("line 1");
        buf.push("line 2");
        buf.push("line 3");

        assert_eq!(buf.lines().len(), 2);
        assert_eq!(buf.lines()[0], "line 2");
        assert_eq!(buf.lines()[1], "line 3");
    }
}
