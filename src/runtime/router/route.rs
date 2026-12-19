//! Route definitions and router state.

use crate::runtime::node::Node;

pub struct Route {
    pub path: String,
    pub view: fn() -> Node,
}

pub struct Router {
    pub routes: Vec<Route>,
}

impl Router {
    pub fn new(_routes: Vec<Route>) -> Self {
        Self { routes: _routes }
    }

    pub fn resolve(&self, _path: &str) -> Option<Node> {
        self.routes
            .iter()
            .find(|route| crate::runtime::router::params::match_path(&route.path, _path).is_some())
            .map(|route| (route.view)())
    }

    pub fn resolve_with_params(&self, path: &str) -> Option<(Node, super::params::Params)> {
        self.routes.iter().find_map(|route| {
            crate::runtime::router::params::match_path(&route.path, path)
                .map(|params| ((route.view)(), params))
        })
    }
}
