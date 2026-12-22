//! Validation of indirect draws.

/// The size in bytes of the arguments of one indirect draw.
pub const DRAW_ARGS_SIZE: u32 = 16;

#[derive(Debug, PartialEq, Eq)]
pub enum DrawError {
    /// The offset is not a multiple of 4.
    UnalignedOffset(u32),
    /// The arguments go past the end of the buffer.
    BufferOverrun { end: u32, size: u32 },
}

/// Check that `count` indirect draws at `offset` fit in a buffer of `size` bytes.
///
/// The caller passes the arguments to the driver with no other check.
pub fn validate_indirect(offset: u32, count: u32, size: u32) -> Result<(), DrawError> {
    if offset % 4 != 0 {
        return Err(DrawError::UnalignedOffset(offset));
    }
    let end = count
        .checked_mul(DRAW_ARGS_SIZE)
        .and_then(|bytes| offset.checked_add(bytes))
        .ok_or(DrawError::BufferOverrun { end: u32::MAX, size })?;
    if end > size {
        return Err(DrawError::BufferOverrun { end, size });
    }
    Ok(())
}

/// Check that the indices `first..first + count` are in a buffer of `size` indices.
///
/// The caller passes the range to the driver with no other check.
pub fn validate_indices(first: u32, count: u32, size: u32) -> Result<(), DrawError> {
    let end = first
        .checked_add(count)
        .ok_or(DrawError::BufferOverrun { end: u32::MAX, size })?;
    if end > size {
        return Err(DrawError::BufferOverrun { end, size });
    }
    Ok(())
}

/// Check that the instances `first..first + count` are in a buffer of `size` instances.
///
/// The caller passes the range to the driver with no other check.
pub fn validate_instances(first: u32, count: u32, size: u32) -> Result<(), DrawError> {
    let end = first
        .checked_add(count)
        .ok_or(DrawError::BufferOverrun { end: u32::MAX, size })?;
    if end > size {
        return Err(DrawError::BufferOverrun { end, size });
    }
    Ok(())
}

/// Check that the vertices `first..first + count` are in a buffer of `size` vertices.
///
/// The caller passes the range to the driver with no other check.
pub fn validate_vertices(first: u32, count: u32, size: u32) -> Result<(), DrawError> {
    let end = first
        .checked_add(count)
        .ok_or(DrawError::BufferOverrun { end: u32::MAX, size })?;
    if end > size {
        return Err(DrawError::BufferOverrun { end, size });
    }
    Ok(())
}
