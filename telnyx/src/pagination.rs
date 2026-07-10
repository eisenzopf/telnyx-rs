//! List responses and auto-pagination.
//!
//! Telnyx paginates two ways:
//!
//! - **Mode A (dominant):** numbered pages via `page[number]` / `page[size]`
//!   query params, with `meta.total_pages` in the response.
//! - **Mode B (a few endpoints):** opaque cursors via `page[after]` /
//!   `page[before]`, mutually exclusive with mode A.
//!
//! Every list operation in this SDK returns [`ListResponse<T>`] (one page) and
//! has a `list_stream` sibling that walks all pages as a
//! [`Stream`]. The generic drivers ([`stream_pages`],
//! [`stream_cursor`]) are public so escape-hatch code can paginate uncovered
//! endpoints the same way.

use crate::error::Error;
use futures_util::{Stream, TryStreamExt, stream};
use std::future::Future;

/// One page of a list endpoint: the items plus pagination metadata.
#[derive(Debug, Clone, serde::Deserialize)]
#[non_exhaustive]
pub struct ListResponse<T> {
    /// The items on this page.
    pub data: Vec<T>,
    /// Pagination metadata (absent on a few endpoints).
    pub meta: Option<PageMeta>,
}

/// Pagination metadata from a list response.
#[derive(Debug, Clone, serde::Deserialize)]
#[non_exhaustive]
pub struct PageMeta {
    /// Total number of pages (mode A).
    pub total_pages: Option<u32>,
    /// Total number of results across all pages (mode A).
    pub total_results: Option<u64>,
    /// The current page number (mode A).
    pub page_number: Option<u32>,
    /// The page size used (mode A).
    pub page_size: Option<u32>,
    /// Opaque cursors (mode B; shape not yet confirmed on every endpoint).
    pub cursors: Option<Cursors>,
    /// Convenience next-page URL some endpoints include.
    pub next: Option<String>,
}

/// Opaque pagination cursors (mode B).
#[derive(Debug, Clone, serde::Deserialize)]
#[non_exhaustive]
pub struct Cursors {
    /// Cursor for the page after this one.
    pub after: Option<String>,
    /// Cursor for the page before this one.
    pub before: Option<String>,
}

impl PageMeta {
    /// Params for the next page, or `None` on the last page (mode A).
    ///
    /// Manual paging: after fetching a page with some params, ask its `meta`
    /// for the params of page n+1 and repeat until this returns `None`.
    pub fn next_page<P: PageParams>(&self, prev: &P) -> Option<P> {
        let current = self.page_number.or(prev.page_number()).unwrap_or(1);
        let total = self.total_pages?;
        if current >= total {
            return None;
        }
        let mut next = prev.clone();
        next.set_page_number(current + 1);
        Some(next)
    }
}

/// Implemented by mode-A (numbered) list params structs.
pub trait PageParams: Clone {
    /// The requested page number, if set.
    fn page_number(&self) -> Option<u32>;
    /// Set the page number to request.
    fn set_page_number(&mut self, n: u32);
}

/// Implemented by mode-B (cursor) list params structs.
pub trait CursorParams: Clone {
    /// The `page[after]` cursor, if set.
    fn page_after(&self) -> Option<&str>;
    /// Set (or clear) the `page[after]` cursor.
    fn set_page_after(&mut self, cursor: Option<String>);
}

/// Drive a mode-A list endpoint through every page, yielding items flat.
///
/// Starts at `params.page_number()` (or 1) and respects `params.page_size`.
/// Stops when `meta.total_pages` is reached or a page comes back empty.
/// Resource `list_stream` methods are thin wrappers over this; use it directly
/// for uncovered endpoints via the escape hatch:
///
/// ```no_run
/// # async fn demo() -> Result<(), telnyx::Error> {
/// use futures_util::TryStreamExt;
/// use telnyx::pagination::stream_pages;
/// use telnyx::ListResponse;
///
/// # let client = telnyx::Client::from_env()?;
/// #[derive(Clone, Default, serde::Serialize)]
/// struct Params {
///     #[serde(rename = "page[number]", skip_serializing_if = "Option::is_none")]
///     page_number: Option<u32>,
///     #[serde(rename = "page[size]", skip_serializing_if = "Option::is_none")]
///     page_size: Option<u32>,
/// }
/// impl telnyx::pagination::PageParams for Params {
///     fn page_number(&self) -> Option<u32> { self.page_number }
///     fn set_page_number(&mut self, n: u32) { self.page_number = Some(n); }
/// }
///
/// let client2 = client.clone();
/// let mut sims = std::pin::pin!(stream_pages(Params::default(), move |p| {
///     let client = client2.clone();
///     async move {
///         client
///             .get::<ListResponse<serde_json::Value>>("/sim_cards")
///             .query(&p)
///             .await
///     }
/// }));
/// while let Some(sim) = sims.try_next().await? {
///     println!("{sim}");
/// }
/// # Ok(())
/// # }
/// ```
pub fn stream_pages<'a, P, T, F, Fut>(
    params: P,
    fetch: F,
) -> impl Stream<Item = Result<T, Error>> + 'a
where
    P: PageParams + 'a,
    T: 'a,
    F: FnMut(P) -> Fut + 'a,
    Fut: Future<Output = Result<ListResponse<T>, Error>> + 'a,
{
    let start = params.page_number().unwrap_or(1);
    stream::try_unfold(
        (params, start, false, fetch),
        move |(mut params, page, done, mut fetch)| async move {
            if done {
                return Ok::<_, Error>(None);
            }
            params.set_page_number(page);
            let resp = fetch(params.clone()).await?;
            let last = resp.data.is_empty()
                || resp
                    .meta
                    .as_ref()
                    .and_then(|m| m.total_pages)
                    .is_some_and(|total| page >= total);
            Ok(Some((resp.data, (params, page + 1, last, fetch))))
        },
    )
    .map_ok(|items| stream::iter(items.into_iter().map(Ok)))
    .try_flatten()
}

/// Drive a mode-B (cursor) list endpoint through every page, yielding items
/// flat. Follows `meta.cursors.after` until it disappears or a page is empty.
pub fn stream_cursor<'a, P, T, F, Fut>(
    params: P,
    fetch: F,
) -> impl Stream<Item = Result<T, Error>> + 'a
where
    P: CursorParams + 'a,
    T: 'a,
    F: FnMut(P) -> Fut + 'a,
    Fut: Future<Output = Result<ListResponse<T>, Error>> + 'a,
{
    stream::try_unfold(
        (params, false, fetch),
        move |(mut params, done, mut fetch)| async move {
            if done {
                return Ok::<_, Error>(None);
            }
            let resp = fetch(params.clone()).await?;
            let next_cursor = resp
                .meta
                .as_ref()
                .and_then(|m| m.cursors.as_ref())
                .and_then(|c| c.after.clone());
            let last = resp.data.is_empty() || next_cursor.is_none();
            params.set_page_after(next_cursor);
            Ok(Some((resp.data, (params, last, fetch))))
        },
    )
    .map_ok(|items| stream::iter(items.into_iter().map(Ok)))
    .try_flatten()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Clone, Default)]
    struct P {
        page_number: Option<u32>,
    }
    impl PageParams for P {
        fn page_number(&self) -> Option<u32> {
            self.page_number
        }
        fn set_page_number(&mut self, n: u32) {
            self.page_number = Some(n);
        }
    }

    fn page(items: &[u32], number: u32, total: u32) -> ListResponse<u32> {
        ListResponse {
            data: items.to_vec(),
            meta: Some(PageMeta {
                total_pages: Some(total),
                total_results: None,
                page_number: Some(number),
                page_size: None,
                cursors: None,
                next: None,
            }),
        }
    }

    #[tokio::test]
    async fn walks_all_pages_and_stops() {
        let items: Vec<u32> = stream_pages(P::default(), |p| async move {
            let n = p.page_number.unwrap();
            assert!(n <= 3, "fetched past the last page");
            Ok(page(&[n * 10, n * 10 + 1], n, 3))
        })
        .try_collect()
        .await
        .unwrap();
        assert_eq!(items, vec![10, 11, 20, 21, 30, 31]);
    }

    #[tokio::test]
    async fn empty_first_page_short_circuits() {
        let items: Vec<u32> = stream_pages(P::default(), |p| async move {
            assert_eq!(p.page_number, Some(1));
            Ok(ListResponse::<u32> {
                data: vec![],
                meta: None,
            })
        })
        .try_collect()
        .await
        .unwrap();
        assert!(items.is_empty());
    }

    #[tokio::test]
    async fn errors_propagate() {
        let mut calls = 0;
        let result: Result<Vec<u32>, _> = stream_pages(P::default(), |_p| {
            calls += 1;
            async move { Err::<ListResponse<u32>, _>(crate::Error::Config("boom".into())) }
        })
        .try_collect()
        .await;
        assert!(result.is_err());
        assert_eq!(calls, 1);
    }

    #[test]
    fn next_page_math() {
        let meta = PageMeta {
            total_pages: Some(3),
            total_results: Some(55),
            page_number: Some(2),
            page_size: Some(25),
            cursors: None,
            next: None,
        };
        let next = meta
            .next_page(&P {
                page_number: Some(2),
            })
            .unwrap();
        assert_eq!(next.page_number, Some(3));

        let last = PageMeta {
            page_number: Some(3),
            ..meta.clone()
        };
        assert!(
            last.next_page(&P {
                page_number: Some(3)
            })
            .is_none()
        );
    }
}
