//! Lightweight arena DOM.
//!
//! Nodes live in a flat `Vec` and refer to each other by [`NodeId`]. This keeps
//! the tree cheap to walk from layout/paint and easy to expose to script later.
//!
//! Parsing currently goes through `markup5ever_rcdom` and is converted into the
//! arena. TODO: implement html5ever's `TreeSink` directly to skip the copy.

use html5ever::tendril::TendrilSink;
use markup5ever_rcdom::{Handle, NodeData, RcDom};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct NodeId(pub usize);

#[derive(Debug, Clone)]
pub enum NodeKind {
    Document,
    Element { tag: String, attrs: Vec<(String, String)> },
    Text(String),
}

#[derive(Debug, Clone)]
pub struct Node {
    pub parent: Option<NodeId>,
    pub children: Vec<NodeId>,
    pub kind: NodeKind,
}

impl Node {
    pub fn tag(&self) -> Option<&str> {
        match &self.kind {
            NodeKind::Element { tag, .. } => Some(tag),
            _ => None,
        }
    }

    pub fn attr(&self, name: &str) -> Option<&str> {
        match &self.kind {
            NodeKind::Element { attrs, .. } => {
                attrs.iter().find(|(k, _)| k == name).map(|(_, v)| v.as_str())
            }
            _ => None,
        }
    }
}

/// Flags scripts can set on elements, matched by the same-named pseudo-classes.
pub const STATE_NAMES: &[&str] =
    &["checked", "disabled", "readonly", "expanded", "collapsed", "current", "selected", "invalid", "busy", "valid", "visited", "focusable", "tabfocus"];

/// The document version an index of (previous, next) element siblings was built for, and the index.
type SiblingIndex = (u64, Vec<(u32, u32)>);

/// What a mutation changed, for restyling only the part of the page it can reach.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mutation {
    /// An attribute or state flag of this element changed.
    Attr(NodeId),
    /// `child` was inserted under, or taken out of, `parent`.
    Children { parent: NodeId, child: NodeId },
    /// The data of this text node changed.
    Text(NodeId),
    /// A node was created (detached): nothing to restyle until it is inserted.
    Created,
}

/// Mutations kept for the next restyle; past this the log gives up and the restyle is a full one.
const MUTATION_LOG_LIMIT: usize = 4096;

#[derive(Debug, Default)]
pub struct Document {
    pub nodes: Vec<Node>,
    /// Bumped by every mutation, so callers can tell when to restyle.
    // TODO: detached nodes stay in `nodes` forever; compact or free-list them
    // if scripts that create lots of short-lived nodes become common.
    pub version: u64,
    /// Runtime state flags (Sciter's `Element.state`), as bits of `STATE_NAMES`.
    states: std::collections::HashMap<NodeId, u32>,
    /// Previous/next element sibling of every node, for the document `version` it was built at.
    siblings: std::cell::RefCell<Option<SiblingIndex>>,
    /// Every mutation since the log was last taken (each one also bumps `version`).
    log: Vec<Mutation>,
    /// More than `MUTATION_LOG_LIMIT` mutations piled up: the log is incomplete.
    log_overflow: bool,
}

mod include;
mod sciter;
mod stylelink;
pub mod vfs;
pub use include::expand as expand_includes;
pub use stylelink::{inline_imports, inline_links};
use include::{media_matches, rewrite_frames};

impl Document {
    pub const ROOT: NodeId = NodeId(0);

    pub fn parse(html: &str) -> Document {
        let html = sciter::hoist_before_body(&sciter::expand_entities(&sciter::close_self_closed(&rewrite_frames(html))));
        let dom = html5ever::parse_document(RcDom::default(), Default::default())
            .from_utf8()
            .read_from(&mut html.as_bytes())
            .expect("reading from a byte slice cannot fail");

        let mut doc = Document::default();
        doc.convert(&dom.document, None);
        doc
    }

    fn convert(&mut self, handle: &Handle, parent: Option<NodeId>) {
        let kind = match &handle.data {
            NodeData::Document => NodeKind::Document,
            // Sciter's `media="platform != 'OSX'"` works on any element: a false one (and its
            // subtree) never enters the document.
            NodeData::Element { attrs, .. }
                if attrs.borrow().iter().any(|a| &*a.name.local == "media" && !media_matches(&a.value)) =>
            {
                return
            }
            // `sciter::hoist_before_body`: the children belong to `<html>`, in front of the body.
            NodeData::Element { name, .. } if &*name.local == "nile-hoist" => {
                let html = std::iter::successors(parent, |p| self.nodes[p.0].parent).find(|p| self.nodes[p.0].parent.is_some_and(|g| self.nodes[g.0].parent.is_none()) && self.nodes[p.0].tag() == Some("html"));
                if let Some(h) = html {
                    for child in handle.children.borrow().iter() {
                        let before = self.nodes.len();
                        self.convert(child, Some(h));
                        if self.nodes.len() > before {
                            // In front of the body, behind what was hoisted before.
                            let body = self.nodes[h.0].children.iter().position(|c| self.nodes[c.0].tag() == Some("body"));
                            if let (Some(moved), Some(b)) = (self.nodes[h.0].children.pop(), body) {
                                self.nodes[h.0].children.insert(b, moved);
                            }
                        }
                    }
                }
                return;
            }
            NodeData::Element { name, attrs, .. } => NodeKind::Element {
                // `rewrite_frames` hid `<frame>` from the HTML parser behind this name.
                tag: match &*name.local {
                    "nile-frame" => "frame".to_string(),
                    "nile-frameset" => "frameset".to_string(),
                    other => other.to_string(),
                },
                attrs: attrs
                    .borrow()
                    .iter()
                    .map(|a| (a.name.local.to_string(), a.value.to_string()))
                    .collect(),
            },
            NodeData::Text { contents } => NodeKind::Text(contents.borrow().to_string()),
            // Comments, doctypes and processing instructions are dropped.
            _ => return,
        };

        let id = NodeId(self.nodes.len());
        self.nodes.push(Node { parent, children: Vec::new(), kind });
        if let Some(p) = parent {
            self.nodes[p.0].children.push(id);
        }
        for child in handle.children.borrow().iter() {
            self.convert(child, Some(id));
        }
    }

    /// How many nodes the arena holds (detached ones included).
    pub fn node_count(&self) -> usize {
        self.nodes.len()
    }

    pub fn node(&self, id: NodeId) -> &Node {
        &self.nodes[id.0]
    }

    /// The element before `id` among its parent's children (the nearest earlier sibling that is an
    /// element). Answered from an index built once per document version, so walking a wide list
    /// is linear, not quadratic.
    pub fn prev_element_sibling(&self, id: NodeId) -> Option<NodeId> {
        self.sibling_pair(id).0
    }

    /// The element after `id` among its parent's children.
    pub fn next_element_sibling(&self, id: NodeId) -> Option<NodeId> {
        self.sibling_pair(id).1
    }

    fn sibling_pair(&self, id: NodeId) -> (Option<NodeId>, Option<NodeId>) {
        const NONE: u32 = u32::MAX;
        let mut cache = self.siblings.borrow_mut();
        if cache.as_ref().is_none_or(|(v, links)| *v != self.version || links.len() != self.nodes.len()) {
            let mut links = vec![(NONE, NONE); self.nodes.len()];
            for node in &self.nodes {
                let mut before = NONE;
                for &c in &node.children {
                    if !matches!(self.nodes[c.0].kind, NodeKind::Element { .. }) {
                        continue;
                    }
                    links[c.0].0 = before;
                    if before != NONE {
                        links[before as usize].1 = c.0 as u32;
                    }
                    before = c.0 as u32;
                }
            }
            *cache = Some((self.version, links));
        }
        let (p, n) = cache.as_ref().expect("built above").1[id.0];
        ((p != NONE).then_some(NodeId(p as usize)), (n != NONE).then_some(NodeId(n as usize)))
    }

    /// The `<body>` element, if present.
    pub fn body(&self) -> Option<NodeId> {
        self.find(|n| n.tag() == Some("body"))
    }

    pub fn find(&self, pred: impl Fn(&Node) -> bool) -> Option<NodeId> {
        self.nodes.iter().position(pred).map(NodeId)
    }

    /// `<script>` elements in document order: classic (`Inline`/`External`) and
    /// `type="module"`. Other types (JSON, templates) are skipped.
    pub fn script_sources(&self) -> Vec<ScriptSource> {
        self.descendants(Document::ROOT)
            .into_iter()
            .filter(|id| self.node(*id).tag() == Some("script"))
            .filter_map(|id| {
                let ty = self.node(id).attr("type").unwrap_or("").trim().to_ascii_lowercase();
                let module = ty == "module";
                if !(module || ty.is_empty() || ty.contains("javascript") || ty.contains("ecmascript")) {
                    return None;
                }
                Some(match (self.node(id).attr("src"), module) {
                    (Some(src), false) => ScriptSource::External(src.to_string()),
                    (Some(src), true) => ScriptSource::ModuleExternal(src.to_string()),
                    (None, false) => ScriptSource::Inline(self.text_content(id)),
                    (None, true) => ScriptSource::ModuleInline(self.text_content(id)),
                })
            })
            .collect()
    }

    /// `id`'s descendants in document order (not including `id`).
    pub fn descendants(&self, id: NodeId) -> Vec<NodeId> {
        let mut out = Vec::new();
        let mut stack: Vec<NodeId> = self.node(id).children.iter().rev().copied().collect();
        while let Some(n) = stack.pop() {
            out.push(n);
            stack.extend(self.node(n).children.iter().rev());
        }
        out
    }

    /// True if `id` is reachable from the document root.
    pub fn is_attached(&self, mut id: NodeId) -> bool {
        loop {
            if id == Document::ROOT {
                return true;
            }
            match self.node(id).parent {
                Some(p) => id = p,
                None => return false,
            }
        }
    }

    /// DOM `textContent`: all descendant text, or the node's own text.
    pub fn text_content(&self, id: NodeId) -> String {
        match &self.node(id).kind {
            NodeKind::Text(t) => t.clone(),
            _ => self
                .descendants(id)
                .into_iter()
                .filter_map(|d| match &self.node(d).kind {
                    NodeKind::Text(t) => Some(t.as_str()),
                    _ => None,
                })
                .collect(),
        }
    }

    /// Whether a runtime state flag is on. `checked`, `disabled`, `readonly` and
    /// `selected` are also on when the HTML attribute is present, as in browsers.
    pub fn has_state(&self, id: NodeId, name: &str) -> bool {
        let Some(bit) = STATE_NAMES.iter().position(|n| *n == name) else { return false };
        self.states.get(&id).is_some_and(|f| f & (1 << bit) != 0)
            || (matches!(name, "checked" | "disabled" | "readonly" | "selected") && self.node(id).attr(name).is_some())
    }

    pub fn set_state(&mut self, id: NodeId, name: &str, on: bool) {
        let Some(bit) = STATE_NAMES.iter().position(|n| *n == name) else { return };
        let flags = self.states.entry(id).or_default();
        let before = *flags;
        if on {
            *flags |= 1 << bit;
        } else {
            *flags &= !(1 << bit);
        }
        if *flags != before {
            self.bump(Mutation::Attr(id));
        }
    }

    // ---- mutation -------------------------------------------------------

    /// Bump `version` and record what changed.
    fn bump(&mut self, m: Mutation) {
        self.version += 1;
        if self.log.len() >= MUTATION_LOG_LIMIT {
            self.log_overflow = true;
        } else {
            self.log.push(m);
        }
    }

    /// The mutations since the last call, or `None` when too many piled up to be tracked (then the caller must
    /// assume anything changed). Either way the log starts empty again.
    pub fn take_mutations(&mut self) -> Option<Vec<Mutation>> {
        let overflow = std::mem::take(&mut self.log_overflow);
        let log = std::mem::take(&mut self.log);
        (!overflow).then_some(log)
    }

    /// Forget the mutations recorded so far (the caller restyles everything).
    pub fn clear_mutations(&mut self) {
        self.log.clear();
        self.log_overflow = false;
    }

    fn push_node(&mut self, kind: NodeKind) -> NodeId {
        self.bump(Mutation::Created);
        self.nodes.push(Node { parent: None, children: Vec::new(), kind });
        NodeId(self.nodes.len() - 1)
    }

    /// A detached element. Tag names are lowercased, as for HTML documents.
    pub fn create_element(&mut self, tag: &str) -> NodeId {
        self.push_node(NodeKind::Element { tag: tag.to_ascii_lowercase(), attrs: Vec::new() })
    }

    pub fn create_text(&mut self, text: &str) -> NodeId {
        self.push_node(NodeKind::Text(text.to_string()))
    }

    /// Remove `id` from its parent (it stays in the arena, detached).
    pub fn detach(&mut self, id: NodeId) {
        if let Some(p) = self.nodes[id.0].parent.take() {
            self.nodes[p.0].children.retain(|c| *c != id);
            self.bump(Mutation::Children { parent: p, child: id });
        }
    }

    pub fn append_child(&mut self, parent: NodeId, child: NodeId) -> Result<(), DomError> {
        self.insert_before(parent, child, None)
    }

    /// Insert `child` under `parent` before `before` (or at the end). Moves the
    /// child if it already has a parent.
    pub fn insert_before(
        &mut self,
        parent: NodeId,
        child: NodeId,
        before: Option<NodeId>,
    ) -> Result<(), DomError> {
        if matches!(self.node(parent).kind, NodeKind::Text(_)) {
            return Err(DomError::HierarchyRequest);
        }
        // A node can't become its own ancestor.
        let mut cur = Some(parent);
        while let Some(n) = cur {
            if n == child {
                return Err(DomError::HierarchyRequest);
            }
            cur = self.node(n).parent;
        }
        if let Some(b) = before {
            if self.node(b).parent != Some(parent) {
                return Err(DomError::NotFound);
            }
        }
        self.detach(child);
        let at = before
            .and_then(|b| self.node(parent).children.iter().position(|c| *c == b))
            .unwrap_or(self.node(parent).children.len());
        self.nodes[parent.0].children.insert(at, child);
        self.nodes[child.0].parent = Some(parent);
        self.bump(Mutation::Children { parent, child });
        Ok(())
    }

    pub fn set_attr(&mut self, id: NodeId, name: &str, value: &str) {
        let name = name.to_ascii_lowercase();
        if let NodeKind::Element { attrs, .. } = &mut self.nodes[id.0].kind {
            match attrs.iter_mut().find(|(k, _)| *k == name) {
                Some((_, v)) => *v = value.to_string(),
                None => attrs.push((name, value.to_string())),
            }
            self.bump(Mutation::Attr(id));
        }
    }

    pub fn remove_attr(&mut self, id: NodeId, name: &str) {
        let name = name.to_ascii_lowercase();
        if let NodeKind::Element { attrs, .. } = &mut self.nodes[id.0].kind {
            let before = attrs.len();
            attrs.retain(|(k, _)| *k != name);
            if attrs.len() != before {
                self.bump(Mutation::Attr(id));
            }
        }
    }

    /// DOM `textContent = ...`: replace children with one text node (or set a
    /// text node's data).
    pub fn set_text_content(&mut self, id: NodeId, text: &str) {
        if let NodeKind::Text(t) = &mut self.nodes[id.0].kind {
            *t = text.to_string();
            self.bump(Mutation::Text(id));
            return;
        }
        // An element whose only child is a text node keeps that node and changes its data: a label or a grid cell
        // set again and again would otherwise leave a detached text node behind each time (detached nodes stay in
        // the arena for good, and every restyle pays for them).
        if let [only] = self.nodes[id.0].children[..] {
            if !text.is_empty() {
                if let NodeKind::Text(t) = &mut self.nodes[only.0].kind {
                    if t != text {
                        *t = text.to_string();
                        self.bump(Mutation::Text(only));
                    }
                    return;
                }
            }
        }
        for c in std::mem::take(&mut self.nodes[id.0].children) {
            self.nodes[c.0].parent = None;
            self.bump(Mutation::Children { parent: id, child: c });
        }
        if !text.is_empty() {
            let t = self.create_text(text);
            let _ = self.append_child(id, t);
        }
    }

    /// DOM `innerHTML = ...`.
    pub fn set_inner_html(&mut self, id: NodeId, html: &str) {
        self.set_text_content(id, "");
        // Parse in a body context. TODO: use html5ever's fragment parser so
        // table rows and friends keep their context.
        let parsed = Document::parse(&format!("<!doctype html><body>{html}"));
        if let Some(body) = parsed.body() {
            for &c in &parsed.node(body).children {
                let copy = self.import(&parsed, c);
                let _ = self.append_child(id, copy);
            }
        }
    }

    /// Deep-copy `src`'s node `id` into this document, detached.
    fn import(&mut self, src: &Document, id: NodeId) -> NodeId {
        let n = self.push_node(src.node(id).kind.clone());
        for &c in &src.node(id).children {
            let copy = self.import(src, c);
            self.nodes[copy.0].parent = Some(n);
            self.nodes[n.0].children.push(copy);
        }
        n
    }

    /// DOM `innerHTML` (serialized children).
    pub fn inner_html(&self, id: NodeId) -> String {
        let mut out = String::new();
        for &c in &self.node(id).children {
            self.serialize(c, &mut out);
        }
        out
    }

    fn serialize(&self, id: NodeId, out: &mut String) {
        const VOID: &[&str] =
            &["area", "base", "br", "col", "embed", "hr", "img", "input", "link", "meta", "source", "track", "wbr"];
        match &self.node(id).kind {
            NodeKind::Text(t) => {
                let raw = self.node(id).parent.is_some_and(|p| matches!(self.node(p).tag(), Some("script" | "style")));
                if raw {
                    out.push_str(t);
                } else {
                    escape(t, false, out);
                }
            }
            NodeKind::Element { tag, attrs } => {
                out.push('<');
                out.push_str(tag);
                for (k, v) in attrs {
                    out.push(' ');
                    out.push_str(k);
                    out.push_str("=\"");
                    escape(v, true, out);
                    out.push('"');
                }
                out.push('>');
                if !VOID.contains(&tag.as_str()) {
                    for &c in &self.node(id).children {
                        self.serialize(c, out);
                    }
                    out.push_str("</");
                    out.push_str(tag);
                    out.push('>');
                }
            }
            NodeKind::Document => {}
        }
    }
}

fn escape(s: &str, attr: bool, out: &mut String) {
    for c in s.chars() {
        match c {
            '&' => out.push_str("&amp;"),
            '<' if !attr => out.push_str("&lt;"),
            '>' if !attr => out.push_str("&gt;"),
            '"' if attr => out.push_str("&quot;"),
            _ => out.push(c),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ScriptSource {
    Inline(String),
    External(String),
    ModuleInline(String),
    ModuleExternal(String),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DomError {
    /// Inserting here would break the tree (cycle, or children under text).
    HierarchyRequest,
    /// The reference node isn't a child of the parent.
    NotFound,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn media_on_any_element_drops_it_when_false() {
        let here = include::platform();
        let html = format!(
            "<body><header media=\"platform != '{here}'\"><b>gone</b></header><nav media=\"platform == '{here}'\">kept</nav></body>"
        );
        let doc = Document::parse(&html);
        assert!(doc.find(|n| n.tag() == Some("header")).is_none());
        assert!(doc.find(|n| n.tag() == Some("b")).is_none());
        assert!(doc.find(|n| n.tag() == Some("nav")).is_some());
    }

    #[test]
    fn mutation_and_serialization() {
        let mut doc = Document::parse(r#"<div id="a">hi</div>"#);
        let v0 = doc.version;
        let div = doc.find(|n| n.tag() == Some("div")).unwrap();
        let span = doc.create_element("SPAN");
        doc.set_attr(span, "class", "x y");
        doc.set_text_content(span, "a < b");
        doc.append_child(div, span).unwrap();
        assert!(doc.version > v0);
        assert_eq!(doc.inner_html(div), r#"hi<span class="x y">a &lt; b</span>"#);
        assert_eq!(doc.text_content(div), "hia < b");
        // Cycles are rejected; moving detaches from the old parent.
        assert_eq!(doc.append_child(span, div), Err(DomError::HierarchyRequest));
        doc.append_child(Document::ROOT, span).unwrap();
        assert_eq!(doc.inner_html(div), "hi");
        doc.set_inner_html(div, "<b>x</b><br>y");
        assert_eq!(doc.inner_html(div), "<b>x</b><br>y");
        let loose = doc.create_element("p");
        assert!(!doc.is_attached(loose));
    }

    #[test]
    fn finds_scripts_and_skips_other_types() {
        let doc = Document::parse(
            r#"<script>a()</script><script src="x.js"></script><script type="module">m()</script>
               <script type="module" src="m.js"></script>
               <script type="text/javascript">b()</script><script type="application/json">{}</script>"#,
        );
        assert_eq!(
            doc.script_sources(),
            vec![
                ScriptSource::Inline("a()".into()),
                ScriptSource::External("x.js".into()),
                ScriptSource::ModuleInline("m()".into()),
                ScriptSource::ModuleExternal("m.js".into()),
                ScriptSource::Inline("b()".into())
            ]
        );
    }

    #[test]
    fn element_siblings_skip_text_and_follow_mutations() {
        let mut doc = Document::parse("<ul id=l><li id=a>1</li> text <li id=b>2</li><li id=c>3</li></ul>");
        let by = |doc: &Document, id: &str| doc.find(|n| n.attr("id") == Some(id)).unwrap();
        let (a, b, c) = (by(&doc, "a"), by(&doc, "b"), by(&doc, "c"));
        assert_eq!((doc.prev_element_sibling(a), doc.next_element_sibling(a)), (None, Some(b)));
        assert_eq!((doc.prev_element_sibling(b), doc.next_element_sibling(b)), (Some(a), Some(c)));
        assert_eq!(doc.next_element_sibling(c), None);
        let ul = by(&doc, "l");
        let d = doc.create_element("li");
        doc.append_child(ul, d).unwrap();
        assert_eq!(doc.next_element_sibling(c), Some(d));
        doc.detach(b);
        assert_eq!((doc.prev_element_sibling(c), doc.next_element_sibling(a)), (Some(a), Some(c)));
    }

    #[test]
    fn state_flags() {
        let mut doc = Document::parse(r#"<input id="a" disabled><input id="b">"#);
        let a = doc.find(|n| n.attr("id") == Some("a")).unwrap();
        let b = doc.find(|n| n.attr("id") == Some("b")).unwrap();
        assert!(doc.has_state(a, "disabled") && !doc.has_state(b, "disabled"));
        let v = doc.version;
        doc.set_state(b, "checked", true);
        assert!(doc.has_state(b, "checked") && doc.version > v);
        doc.set_state(b, "checked", false);
        assert!(!doc.has_state(b, "checked") && !doc.has_state(b, "nonsense"));
    }

    #[test]
    fn parses_body_and_attributes() {
        let doc = Document::parse(r#"<div id="a" style="color: red">hi</div>"#);
        let div = doc.find(|n| n.tag() == Some("div")).unwrap();
        assert_eq!(doc.node(div).attr("id"), Some("a"));
        assert!(doc.body().is_some());
    }
}
