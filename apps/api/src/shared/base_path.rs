use axum::Router;
use std::str::FromStr;

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct BasePath(Option<String>);

impl BasePath {
    pub fn mount(&self, routes: Router) -> Router {
        match &self.0 {
            Some(prefix) => Router::new().nest(prefix, routes),
            None => routes,
        }
    }

    pub fn absolute(&self, path: &str) -> String {
        format!("{}{path}", self.0.as_deref().unwrap_or_default())
    }
}

impl FromStr for BasePath {
    type Err = String;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        if value == "/" {
            return Ok(Self(None));
        }
        let segments = value
            .strip_prefix('/')
            .and_then(|path| path.strip_suffix('/'))
            .ok_or_else(|| invalid(value))?;
        let is_valid = segments.split('/').all(|segment| {
            !segment.is_empty()
                && segment
                    .chars()
                    .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_')
        });
        if !is_valid {
            return Err(invalid(value));
        }
        Ok(Self(Some(format!("/{segments}"))))
    }
}

fn invalid(value: &str) -> String {
    format!("{value:?} is not a path like /codename-run/")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_the_root_and_clean_prefixes() {
        assert_eq!("/".parse(), Ok(BasePath(None)));
        assert_eq!(
            "/codename-run/".parse(),
            Ok(BasePath(Some("/codename-run".into())))
        );
    }

    #[test]
    fn rejects_everything_else() {
        for value in ["", "run", "/run", "run/", "//", "/a//b/", "/{id}/", "/a b/"] {
            assert!(value.parse::<BasePath>().is_err(), "{value}");
        }
    }
}
