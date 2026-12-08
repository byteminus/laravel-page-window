use serde::Deserialize;
use std::{error::Error, fmt};

/// Optional one-based page and page-size query parameters.
#[derive(Debug, Default, Deserialize)]
pub struct PageQuery {
    pub page: Option<u64>,
    pub per_page: Option<u32>,
}

/// An offset and limit calculated from a validated query.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct PageWindow {
    pub offset: u64,
    pub limit: u32,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum PaginationError {
    InvalidLimits,
    InvalidPage,
    InvalidPageSize,
    OffsetTooLarge,
}

impl fmt::Display for PaginationError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(match self {
            Self::InvalidLimits => "pagination limits are invalid",
            Self::InvalidPage => "page must be at least one",
            Self::InvalidPageSize => "per_page is outside the permitted range",
            Self::OffsetTooLarge => "page exceeds the configured maximum offset",
        })
    }
}

impl Error for PaginationError {}

/// Limits suitable for passing directly to a database query.
#[derive(Clone, Copy, Debug)]
pub struct PageLimits {
    default_size: u32,
    max_size: u32,
    max_offset: u64,
}

impl PageLimits {
    pub fn new(default_size: u32, max_size: u32, max_offset: u64) -> Result<Self, PaginationError> {
        if default_size == 0 || default_size > max_size {
            return Err(PaginationError::InvalidLimits);
        }
        Ok(Self {
            default_size,
            max_size,
            max_offset,
        })
    }

    pub fn window(self, query: PageQuery) -> Result<PageWindow, PaginationError> {
        let page_index = query
            .page
            .unwrap_or(1)
            .checked_sub(1)
            .ok_or(PaginationError::InvalidPage)?;
        let limit = query.per_page.unwrap_or(self.default_size);
        if limit == 0 || limit > self.max_size {
            return Err(PaginationError::InvalidPageSize);
        }
        let offset = page_index
            .checked_mul(u64::from(limit))
            .filter(|offset| *offset <= self.max_offset)
            .ok_or(PaginationError::OffsetTooLarge)?;
        Ok(PageWindow { offset, limit })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn resolves_defaults_and_explicit_query() {
        let limits = PageLimits::new(20, 50, 100).unwrap();
        assert_eq!(
            limits.window(PageQuery::default()),
            Ok(PageWindow {
                offset: 0,
                limit: 20
            })
        );
        let query = serde_urlencoded::from_str("page=3&per_page=15").unwrap();
        assert_eq!(
            limits.window(query),
            Ok(PageWindow {
                offset: 30,
                limit: 15
            })
        );
    }

    #[test]
    fn rejects_invalid_and_expensive_queries() {
        let limits = PageLimits::new(20, 50, 100).unwrap();
        for (raw, expected) in [
            ("page=0", PaginationError::InvalidPage),
            ("per_page=0", PaginationError::InvalidPageSize),
            ("per_page=51", PaginationError::InvalidPageSize),
            ("page=7", PaginationError::OffsetTooLarge),
            ("page=18446744073709551615", PaginationError::OffsetTooLarge),
        ] {
            assert_eq!(
                limits.window(serde_urlencoded::from_str(raw).unwrap()),
                Err(expected)
            );
        }
        assert!(matches!(
            PageLimits::new(0, 50, 100),
            Err(PaginationError::InvalidLimits)
        ));
        assert!(serde_urlencoded::from_str::<PageQuery>("page=-1").is_err());
    }
}
