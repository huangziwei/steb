//! The donation page a bare `.azw3` href serves, parsed for the
//! [`DownloadToken`] its meta refresh carries back to the file.

use super::url::{BadUrl, DownloadHref, DownloadToken};

#[derive(Debug)]
pub enum ParseError {
    /// No `<meta http-equiv="refresh">` with a `url=` in the markup.
    NoRefresh,
    Url(BadUrl),
}

impl std::fmt::Display for ParseError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ParseError::NoRefresh => write!(f, "no download link on the donation page"),
            ParseError::Url(e) => write!(f, "{e}"),
        }
    }
}

impl std::error::Error for ParseError {}

/// The `url=` target in the `content` of the `<meta http-equiv="refresh">`.
fn refresh_target(html: &str) -> Option<&str> {
    let at = html.find("http-equiv=\"refresh\"")?;
    let open = html[..at].rfind("<meta ")?;
    let tag = &html[open..open + html[open..].find('>')?];
    let start = tag.find("content=\"")? + "content=\"".len();
    let content = &tag[start..start + tag[start..].find('"')?];
    content.split_once("url=").map(|(_, url)| url)
}

/// The [`DownloadToken`] on the donation page `href` served.
pub fn parse(html: &str, href: &DownloadHref) -> Result<DownloadToken, ParseError> {
    let target = refresh_target(html).ok_or(ParseError::NoRefresh)?;
    DownloadToken::parse(target, href).map_err(ParseError::Url)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::se::book;
    use crate::se::url::Endpoint;

    const BOOK: &str = include_str!("../../tests/fixtures/book-dracula.html");
    const DONATION: &str = include_str!("../../tests/fixtures/donation-dracula.html");

    #[test]
    fn the_book_page_href_leads_through_its_donation_page_to_the_file() {
        let href = book::parse(BOOK).unwrap().azw3;
        assert_eq!(
            Endpoint::DonationPage(href.clone()).to_url(),
            "https://standardebooks.org/ebooks/bram-stoker/dracula/downloads/bram-stoker_dracula.azw3"
        );
        let token = parse(DONATION, &href).unwrap();
        assert_eq!(
            Endpoint::Download(href, token).to_url(),
            "https://standardebooks.org/ebooks/bram-stoker/dracula/downloads/bram-stoker_dracula.azw3\
             ?download-token=1797809834.836db6dbd8eeca02bafad256e33b78abd9992f7d6f9f2446685d2c92b151e5de"
        );
    }

    #[test]
    fn another_books_donation_page_is_refused() {
        let iliad =
            DownloadHref::parse("/ebooks/homer/the-iliad/downloads/homer_the-iliad.azw3").unwrap();
        assert!(matches!(parse(DONATION, &iliad), Err(ParseError::Url(_))));
    }

    #[test]
    fn a_page_with_no_refresh_is_an_error_not_a_silent_miss() {
        let href = book::parse(BOOK).unwrap().azw3;
        assert!(matches!(parse(BOOK, &href), Err(ParseError::NoRefresh)));
    }

    #[test]
    fn a_refresh_without_a_token_is_refused() {
        let href = book::parse(BOOK).unwrap().azw3;
        let html = r#"<meta http-equiv="refresh" content="0; url=/ebooks/bram-stoker/dracula/downloads/bram-stoker_dracula.azw3?source=download" />"#;
        assert!(matches!(parse(html, &href), Err(ParseError::Url(_))));
    }
}
