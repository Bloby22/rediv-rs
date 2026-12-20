//! [`Router<T>`]: an ordered set of routes with specificity-based
//! matching, guards and redirect resolution.
//!
//! `T` is whatever a matched route should produce — a page enum, a
//! component function, a string. The router itself never renders.

use std::cmp::Ordering;
use std::rc::Rc;

use crate::pattern::{Pattern, PatternError};
use crate::url::{Location, Params, Query};

/// What a guard decided about a navigation.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum GuardDecision {
    /// Let the navigation through.
    Allow,
    /// Send the navigation somewhere else instead. The target may be
    /// absolute (`/login?next=/admin`) or relative to the current
    /// path's parent (`login` from `/admin/panel` goes to
    /// `/admin/login`).
    Redirect(String),
    /// Stop the navigation, optionally with a reason for the UI.
    Block { reason: Option<String> },
}

impl GuardDecision {
    /// Allow the navigation.
    pub fn allow() -> GuardDecision {
        GuardDecision::Allow
    }

    /// Redirect to `target`.
    pub fn redirect(target: impl Into<String>) -> GuardDecision {
        GuardDecision::Redirect(target.into())
    }

    /// Block with no reason.
    pub fn block() -> GuardDecision {
        GuardDecision::Block { reason: None }
    }

    /// Block with a reason.
    pub fn block_with(reason: impl Into<String>) -> GuardDecision {
        GuardDecision::Block {
            reason: Some(reason.into()),
        }
    }
}

/// What a guard sees about the navigation it is judging.
#[derive(Clone, Copy, Debug)]
pub struct GuardContext<'a> {
    /// The location being navigated to.
    pub location: &'a Location,
    /// Parameters captured by the matched pattern.
    pub params: &'a Params,
    /// The pattern that matched.
    pub pattern: &'a Pattern,
}

impl GuardContext<'_> {
    /// A captured parameter by name.
    pub fn param(&self, name: &str) -> Option<&str> {
        self.params.get(name)
    }

    /// The query string of the target location.
    pub fn query(&self) -> &Query {
        &self.location.query
    }

    /// The target path.
    pub fn path(&self) -> &str {
        &self.location.path
    }
}

/// A guard function. Guards run in registration order — global guards
/// first, then group guards, then the route's own — and the first
/// decision that is not [`GuardDecision::Allow`] wins.
pub type Guard = Rc<dyn Fn(&GuardContext<'_>) -> GuardDecision>;

/// Wrap a closure as a [`Guard`], for APIs that take guards in a list.
pub fn guard_fn<F>(guard: F) -> Guard
where
    F: Fn(&GuardContext<'_>) -> GuardDecision + 'static,
{
    Rc::new(guard)
}

/// One registered route: a pattern, its value and its guards.
pub struct Route<T> {
    /// The route's pattern.
    pub pattern: Pattern,
    /// The value a match produces.
    pub value: T,
    guards: Vec<Guard>,
}

impl<T> Route<T> {
    fn new(pattern: Pattern, value: T) -> Route<T> {
        Route {
            pattern,
            value,
            guards: Vec::new(),
        }
    }

    /// Add a guard to this route, builder style. This is how guards
    /// attach right after registering a route:
    ///
    /// ```ignore
    /// router.route("/admin", Page::Admin)?.guard(|_| GuardDecision::block());
    /// ```
    pub fn guard<F>(&mut self, guard: F) -> &mut Self
    where
        F: Fn(&GuardContext<'_>) -> GuardDecision + 'static,
    {
        self.guards.push(guard_fn(guard));
        self
    }

    /// How many guards are attached to this route (not counting global
    /// or group guards, which are folded in when routes are mounted).
    pub fn guard_count(&self) -> usize {
        self.guards.len()
    }
}

impl<T: Clone> Clone for Route<T> {
    fn clone(&self) -> Self {
        Route {
            pattern: self.pattern.clone(),
            value: self.value.clone(),
            guards: self.guards.clone(),
        }
    }
}

/// A successful match, borrowing the route's value from the router.
#[derive(Clone, Debug)]
pub struct Matched<'a, T> {
    /// The matched route's value.
    pub value: &'a T,
    /// The pattern that matched.
    pub pattern: &'a Pattern,
    /// Captured parameters, decoded.
    pub params: Params,
    /// The full location that was matched (path, query, fragment).
    pub location: Location,
}

impl<T> Matched<'_, T> {
    /// A captured parameter by name.
    pub fn param(&self, name: &str) -> Option<&str> {
        self.params.get(name)
    }

    /// The query string of the matched location.
    pub fn query(&self) -> &Query {
        &self.location.query
    }

    /// The fragment of the matched location, if any.
    pub fn fragment(&self) -> Option<&str> {
        self.location.fragment.as_deref()
    }
}

/// The result of resolving a location once, without following
/// redirects. See [`Router::resolve_once`].
#[derive(Clone, Debug)]
pub enum OnceResolution<'a, T> {
    /// A route matched and every guard allowed it.
    Matched(Matched<'a, T>),
    /// A guard redirected. `to` is the resolved absolute target.
    Redirect { to: String, from: Location },
    /// A guard blocked the navigation.
    Blocked {
        location: Location,
        pattern: Pattern,
        reason: Option<String>,
    },
    /// No route matched.
    NotFound { location: Location },
}

/// The result of resolving a location, following guard redirects up
/// to the router's limit. See [`Router::resolve`].
#[derive(Clone, Debug)]
pub enum Resolution<'a, T> {
    /// A route matched and every guard allowed it. `redirects` is the
    /// chain of targets that led here, empty for a direct match.
    Matched {
        matched: Matched<'a, T>,
        redirects: Vec<String>,
    },
    /// A guard blocked the navigation (possibly after redirects).
    Blocked {
        location: Location,
        pattern: Pattern,
        reason: Option<String>,
        redirects: Vec<String>,
    },
    /// No route matched (possibly after redirects).
    NotFound {
        location: Location,
        redirects: Vec<String>,
    },
    /// Redirects looped back to a visited location, or ran past the
    /// redirect limit. `chain` lists every location visited, ending
    /// with the target that closed the loop or exceeded the limit.
    RedirectLoop { chain: Vec<String> },
}

impl<'a, T> Resolution<'a, T> {
    /// The match, if resolution ended in one.
    pub fn matched(&self) -> Option<&Matched<'a, T>> {
        match self {
            Resolution::Matched { matched, .. } => Some(matched),
            _ => None,
        }
    }

    /// Whether resolution ended in a match.
    pub fn is_matched(&self) -> bool {
        self.matched().is_some()
    }

    /// The redirect targets that were followed, in order.
    pub fn redirects(&self) -> &[String] {
        match self {
            Resolution::Matched { redirects, .. }
            | Resolution::Blocked { redirects, .. }
            | Resolution::NotFound { redirects, .. } => redirects,
            Resolution::RedirectLoop { chain } => chain,
        }
    }
}

/// A set of routes sharing a prefix and, optionally, guards.
///
/// Build one with [`RouteGroup::new`], register routes on it the same
/// way as on a [`Router`], then [`Router::mount`] it. Prefix
/// parameters are captured together with the child route's own:
/// a group at `/orgs/:org` with a route `/members/:id` matches
/// `/orgs/acme/members/7` with both `org` and `id` captured.
pub struct RouteGroup<T> {
    prefix: Pattern,
    guards: Vec<Guard>,
    routes: Vec<Route<T>>,
}

impl<T> RouteGroup<T> {
    /// Start a group under `prefix`. The prefix must not contain a
    /// wildcard.
    pub fn new(prefix: &str) -> Result<RouteGroup<T>, PatternError> {
        let prefix = Pattern::parse(prefix)?;
        if prefix.has_wildcard() {
            return Err(PatternError::WildcardInPrefix {
                pattern: prefix.to_string(),
            });
        }
        Ok(RouteGroup {
            prefix,
            guards: Vec::new(),
            routes: Vec::new(),
        })
    }

    /// Add a guard that runs for every route in the group, before the
    /// route's own guards.
    pub fn guard<F>(&mut self, guard: F) -> &mut Self
    where
        F: Fn(&GuardContext<'_>) -> GuardDecision + 'static,
    {
        self.guards.push(guard_fn(guard));
        self
    }

    /// Register a route inside the group. The pattern is relative to
    /// the prefix; `/` is the group root itself. Returns the route so
    /// guards can be chained onto it.
    pub fn route(&mut self, pattern: &str, value: T) -> Result<&mut Route<T>, PatternError> {
        let pattern = Pattern::parse(pattern)?.prefixed_by(&self.prefix)?;
        self.routes.push(Route::new(pattern, value));
        Ok(self.routes.last_mut().expect("route just pushed"))
    }

    /// The group's prefix pattern.
    pub fn prefix(&self) -> &Pattern {
        &self.prefix
    }
}

/// The router: routes plus global guards and a redirect limit.
///
/// Matching is by specificity, not registration order: at the first
/// segment where two matching patterns differ in kind, static beats
/// `:param` beats `*wildcard`, and an exact end beats a wildcard.
/// Registration order only breaks exact ties (two patterns of the same
/// shape, such as `/users/:id` and `/users/:name`).
pub struct Router<T> {
    routes: Vec<Route<T>>,
    global_guards: Vec<Guard>,
    max_redirects: usize,
}

impl<T> Default for Router<T> {
    fn default() -> Self {
        Router::new()
    }
}

impl<T: Clone> Clone for Router<T> {
    fn clone(&self) -> Self {
        Router {
            routes: self.routes.clone(),
            global_guards: self.global_guards.clone(),
            max_redirects: self.max_redirects,
        }
    }
}

impl<T> Router<T> {
    /// An empty router with the default redirect limit of 10.
    pub fn new() -> Router<T> {
        Router {
            routes: Vec::new(),
            global_guards: Vec::new(),
            max_redirects: 10,
        }
    }

    /// Set how many guard redirects [`Router::resolve`] follows before
    /// giving up with [`Resolution::RedirectLoop`]. Zero means any
    /// redirect is a loop.
    pub fn set_max_redirects(&mut self, max_redirects: usize) -> &mut Self {
        self.max_redirects = max_redirects;
        self
    }

    /// The current redirect limit.
    pub fn max_redirects(&self) -> usize {
        self.max_redirects
    }

    /// Register a route. Returns the route so guards can be chained:
    ///
    /// ```ignore
    /// router.route("/users/:id", Page::User)?;
    /// router.route("/admin", Page::Admin)?.guard(require_login);
    /// ```
    pub fn route(&mut self, pattern: &str, value: T) -> Result<&mut Route<T>, PatternError> {
        let pattern = Pattern::parse(pattern)?;
        self.routes.push(Route::new(pattern, value));
        Ok(self.routes.last_mut().expect("route just pushed"))
    }

    /// Add a global guard, run before route guards for every match.
    /// Global guards do not run when nothing matches.
    pub fn before_each<F>(&mut self, guard: F) -> &mut Self
    where
        F: Fn(&GuardContext<'_>) -> GuardDecision + 'static,
    {
        self.global_guards.push(guard_fn(guard));
        self
    }

    /// Mount a [`RouteGroup`]: its routes join this router with their
    /// prefixed patterns, and the group's guards run before each
    /// route's own guards.
    pub fn mount(&mut self, group: RouteGroup<T>) -> &mut Self {
        for mut route in group.routes {
            let mut guards = group.guards.clone();
            guards.append(&mut route.guards);
            route.guards = guards;
            self.routes.push(route);
        }
        self
    }

    /// Nest another router under a prefix. The other router's global
    /// guards become per-route guards (after this router's globals),
    /// and its redirect limit is discarded.
    pub fn nest(&mut self, prefix: &str, other: Router<T>) -> Result<&mut Self, PatternError> {
        let prefix = Pattern::parse(prefix)?;
        if prefix.has_wildcard() {
            return Err(PatternError::WildcardInPrefix {
                pattern: prefix.to_string(),
            });
        }
        // Validate every join before mutating, so a bad nest leaves
        // the router untouched.
        let mut joined = Vec::with_capacity(other.routes.len());
        for route in &other.routes {
            joined.push(route.pattern.prefixed_by(&prefix)?);
        }
        for (mut route, pattern) in other.routes.into_iter().zip(joined) {
            route.pattern = pattern;
            let mut guards = other.global_guards.clone();
            guards.append(&mut route.guards);
            route.guards = guards;
            self.routes.push(route);
        }
        Ok(self)
    }

    /// All registered routes, in registration order.
    pub fn routes(&self) -> &[Route<T>] {
        &self.routes
    }

    /// Number of registered routes.
    pub fn len(&self) -> usize {
        self.routes.len()
    }

    /// Whether no routes are registered.
    pub fn is_empty(&self) -> bool {
        self.routes.is_empty()
    }

    /// Match a path against the routes, ignoring guards. The most
    /// specific matching pattern wins. Query and fragment in the input
    /// are parsed into the returned [`Matched::location`].
    pub fn match_path(&self, path: &str) -> Option<Matched<'_, T>> {
        self.match_location(&Location::parse(path))
    }

    /// [`Router::match_path`] for an already parsed location.
    pub fn match_location(&self, location: &Location) -> Option<Matched<'_, T>> {
        let mut best: Option<(&Route<T>, Params)> = None;
        for route in &self.routes {
            if let Some(params) = route.pattern.match_location(location) {
                let better = match &best {
                    None => true,
                    Some((current, _)) => {
                        route.pattern.compare_specificity(&current.pattern) == Ordering::Greater
                    }
                };
                if better {
                    best = Some((route, params));
                }
            }
        }
        best.map(|(route, params)| Matched {
            value: &route.value,
            pattern: &route.pattern,
            params,
            location: location.clone(),
        })
    }

    /// Resolve a path once: match, then run guards, but do not follow
    /// a redirect. Use this when the caller wants to perform the
    /// redirect itself (for example by pushing it onto history).
    pub fn resolve_once(&self, path: &str) -> OnceResolution<'_, T> {
        self.resolve_location_once(&Location::parse(path))
    }

    /// [`Router::resolve_once`] for an already parsed location.
    pub fn resolve_location_once(&self, location: &Location) -> OnceResolution<'_, T> {
        let Some(matched) = self.match_location(location) else {
            return OnceResolution::NotFound {
                location: location.clone(),
            };
        };
        // Find the route again to reach its guards. The matched
        // pattern pointer identifies it.
        let route = self
            .routes
            .iter()
            .find(|route| std::ptr::eq(&route.pattern, matched.pattern))
            .expect("matched pattern belongs to a route");
        let context = GuardContext {
            location,
            params: &matched.params,
            pattern: &route.pattern,
        };
        for guard in self.global_guards.iter().chain(route.guards.iter()) {
            match guard(&context) {
                GuardDecision::Allow => {}
                GuardDecision::Redirect(target) => {
                    return OnceResolution::Redirect {
                        to: resolve_redirect_target(location, &target),
                        from: location.clone(),
                    };
                }
                GuardDecision::Block { reason } => {
                    return OnceResolution::Blocked {
                        location: location.clone(),
                        pattern: route.pattern.clone(),
                        reason,
                    };
                }
            }
        }
        OnceResolution::Matched(matched)
    }

    /// Resolve a path, following guard redirects until a route
    /// matches, a guard blocks, nothing matches, or the redirects
    /// loop / exceed [`Router::max_redirects`].
    pub fn resolve(&self, path: &str) -> Resolution<'_, T> {
        self.resolve_location(&Location::parse(path))
    }

    /// [`Router::resolve`] for an already parsed location.
    pub fn resolve_location(&self, location: &Location) -> Resolution<'_, T> {
        let mut current = location.clone();
        let mut redirects: Vec<String> = Vec::new();
        let mut visited: Vec<String> = vec![current.to_string()];
        loop {
            match self.resolve_location_once(&current) {
                OnceResolution::Matched(matched) => {
                    return Resolution::Matched { matched, redirects };
                }
                OnceResolution::Blocked {
                    location,
                    pattern,
                    reason,
                } => {
                    return Resolution::Blocked {
                        location,
                        pattern,
                        reason,
                        redirects,
                    };
                }
                OnceResolution::NotFound { location } => {
                    return Resolution::NotFound {
                        location,
                        redirects,
                    };
                }
                OnceResolution::Redirect { to, .. } => {
                    if redirects.len() >= self.max_redirects || visited.contains(&to) {
                        let mut chain = visited;
                        chain.push(to);
                        return Resolution::RedirectLoop { chain };
                    }
                    redirects.push(to.clone());
                    visited.push(to.clone());
                    current = Location::parse(&to);
                }
            }
        }
    }
}

/// Resolve a guard's redirect target against the current location:
/// absolute targets stand, relative ones resolve against the current
/// path's parent directory, and a query-only target (`?tab=2`) keeps
/// the current path.
fn resolve_redirect_target(current: &Location, target: &str) -> String {
    if target.starts_with('/') || crate::url::is_external_url(target) {
        return target.to_owned();
    }
    if let Some(query) = target.strip_prefix('?') {
        return format!("{}?{query}", current.path);
    }
    if target.starts_with('#') {
        return format!("{}{target}", current.path);
    }
    let parent = match current.path.rfind('/') {
        Some(0) | None => "/".to_owned(),
        Some(index) => format!("{}/", &current.path[..index]),
    };
    format!("{parent}{target}")
}
