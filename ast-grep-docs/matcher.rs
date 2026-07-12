//! This module defines the core `Matcher` trait in ast-grep.
//!
//! `Matcher` has three notable implementations in this module:
//! * Pattern: matches against a tree-sitter node based on its tree structure.
//! * KindMatcher: matches a node based on its `kind`
//! * RegexMatcher: matches a node based on its textual content using regex.

mod kind;
mod node_match;
mod pattern;
mod text;

use crate::Doc;
use crate::{Node, meta_var::MetaVarEnv};

use bit_set::BitSet;
use std::borrow::Cow;

pub use kind::{KindMatcher, KindMatcherError, kind_utils};
pub use node_match::NodeMatch;
pub use pattern::{DumpPattern, Pattern, PatternBuilder, PatternError, PatternNode};
pub use text::{RegexMatcher, RegexMatcherError};

/// `Matcher` defines whether a tree-sitter node matches certain pattern,
/// and update the matched meta-variable values in `MetaVarEnv`.
///
/// N.B. At least one positive term is required for matching.
///
/// # Example
///
/// ```rust
/// use ast_grep_core::matcher::{Matcher, MatcherExt};
///
/// // Using a string pattern directly
/// let pattern: &str = "let $A = $B";
/// // The pattern can match nodes using match_node or match_node_with_env
/// ```
pub trait Matcher {
  /// Returns the node when the input matches or `None` if not matched.
  ///
  /// The return value is usually the input node itself, but it can be a different node.
  /// For example, the `Has` matcher can return a child or descendant node.
  ///
  /// # Parameters
  /// - `node`: The AST node to match against
  /// - `env`: Mutable reference to the meta-variable environment, updated with captures
  fn match_node_with_env<'tree, D: Doc>(
    &self,
    _node: Node<'tree, D>,
    _env: &mut Cow<MetaVarEnv<'tree, D>>,
  ) -> Option<Node<'tree, D>>;

  /// Returns a bitset for all possible target node kind ids.
  ///
  /// Returns `None` if the matcher needs to try against all node kinds.
  /// This is used for optimization to skip unnecessary matching attempts.
  fn potential_kinds(&self) -> Option<BitSet> {
    None
  }

  /// Returns the match length for replacement purposes.
  ///
  /// This skips trailing anonymous child nodes to exclude punctuation.
  /// Not included in `NodeMatch` since it is only used in replace operations.
  fn get_match_len<D: Doc>(&self, _node: Node<'_, D>) -> Option<usize> {
    None
  }
}

/// `MatcherExt` provides additional utility methods for `Matcher`.
///
/// This trait is automatically implemented for all types that implement [`Matcher`].
/// It provides convenient methods for common matching operations.
///
/// N.B. This trait is not intended to be implemented by users.
///
/// # Example
///
/// ```rust
/// use ast_grep_core::matcher::MatcherExt;
///
/// let pattern = "let $A = $B";
/// // Use match_node or find_node directly on patterns
/// ```
pub trait MatcherExt: Matcher {
  /// Matches a single node and returns a `NodeMatch` with captured variables.
  ///
  /// # Example
  ///
  /// ```rust
  /// use ast_grep_core::matcher::MatcherExt;
  ///
  /// // pattern.match_node(node) returns Option<NodeMatch>
  /// ```
  fn match_node<'tree, D: Doc>(&self, node: Node<'tree, D>) -> Option<NodeMatch<'tree, D>> {
    // in future we might need to customize initial MetaVarEnv
    let mut env = Cow::Owned(MetaVarEnv::new());
    let node = self.match_node_with_env(node, &mut env)?;
    Some(NodeMatch::new(node, env.into_owned()))
  }

  /// Performs a depth-first search to find the first matching node.
  ///
  /// This searches through the node and all its descendants.
  ///
  /// # Example
  ///
  /// ```rust
  /// use ast_grep_core::matcher::MatcherExt;
  ///
  /// // pattern.find_node(root) searches from root downward
  /// ```
  fn find_node<'tree, D: Doc>(&self, node: Node<'tree, D>) -> Option<NodeMatch<'tree, D>> {
    for n in node.dfs() {
      if let Some(ret) = self.match_node(n.clone()) {
        return Some(ret);
      }
    }
    None
  }
}

impl<T> MatcherExt for T where T: Matcher {}

impl Matcher for str {
  fn match_node_with_env<'tree, D: Doc>(
    &self,
    node: Node<'tree, D>,
    env: &mut Cow<MetaVarEnv<'tree, D>>,
  ) -> Option<Node<'tree, D>> {
    let pattern = Pattern::new(self, node.lang().clone());
    pattern.match_node_with_env(node, env)
  }

  fn get_match_len<D: Doc>(&self, node: Node<'_, D>) -> Option<usize> {
    let pattern = Pattern::new(self, node.lang().clone());
    pattern.get_match_len(node)
  }
}

impl<T> Matcher for &T
where
  T: Matcher + ?Sized,
{
  fn match_node_with_env<'tree, D: Doc>(
    &self,
    node: Node<'tree, D>,
    env: &mut Cow<MetaVarEnv<'tree, D>>,
  ) -> Option<Node<'tree, D>> {
    (**self).match_node_with_env(node, env)
  }

  fn potential_kinds(&self) -> Option<BitSet> {
    (**self).potential_kinds()
  }

  fn get_match_len<D: Doc>(&self, node: Node<'_, D>) -> Option<usize> {
    (**self).get_match_len(node)
  }
}

/// A matcher that matches any node.
///
/// This is the identity element for AND operations - combining any pattern
/// with `MatchAll` using AND will just match the original pattern.
///
/// # Example
///
/// ```rust
/// use ast_grep_core::matcher::{MatchAll, MatcherExt};
/// use ast_grep_core::{Root, Language};
/// use ast_grep_core::language::Tsx;
///
/// let code = Root::str("let x = 1", Tsx);
/// let matcher = MatchAll;
/// // This will match any node in the AST
/// ```
pub struct MatchAll;
impl Matcher for MatchAll {
  fn match_node_with_env<'tree, D: Doc>(
    &self,
    node: Node<'tree, D>,
    _env: &mut Cow<MetaVarEnv<'tree, D>>,
  ) -> Option<Node<'tree, D>> {
    Some(node)
  }

  fn potential_kinds(&self) -> Option<BitSet> {
    // return None to match anything
    None
  }
}

/// A matcher that matches nothing.
///
/// This is the identity element for OR operations - combining any pattern
/// with `MatchNone` using OR will just match the original pattern.
///
/// # Example
///
/// ```rust
/// use ast_grep_core::matcher::{MatchNone, MatcherExt};
///
/// let matcher = MatchNone;
/// // This will never match any node
/// ```
pub struct MatchNone;
impl Matcher for MatchNone {
  fn match_node_with_env<'tree, D: Doc>(
    &self,
    _node: Node<'tree, D>,
    _env: &mut Cow<MetaVarEnv<'tree, D>>,
  ) -> Option<Node<'tree, D>> {
    None
  }

  fn potential_kinds(&self) -> Option<BitSet> {
    // matches nothing
    Some(BitSet::new())
  }
}
