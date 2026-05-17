//! Ported from `tests/YGPersistentNodeCloningTest.cpp` (upstream).
//!
//! Upstream wraps each node in a `NodeWrapper` so it can attach a context
//! pointer and observe clone-callback invocations. The Rust port follows
//! the same shape: a small `Node` wrapper struct tracks which nodes are
//! cloned by accumulating into a shared `Vec`.

#[macro_use]
mod common;

use std::cell::RefCell;
use std::rc::Rc;

use yoga::{
    Direction, Display, NodeRef, PositionType, YG_UNDEFINED,
};

#[derive(Clone)]
struct NodeWrapper {
    node: NodeRef,
    children: Vec<Rc<NodeWrapper>>,
    id: usize,
}

impl PartialEq for NodeWrapper {
    fn eq(&self, other: &Self) -> bool {
        self.id == other.id
    }
}

fn make(config: &yoga::ConfigRef, id: usize, children: Vec<Rc<NodeWrapper>>) -> Rc<NodeWrapper> {
    let node = NodeRef::with_config(config.clone());
    node.set_context(id);
    for child in &children {
        node.add_child(&child.node);
    }
    Rc::new(NodeWrapper { node, children, id })
}

fn clone_wrapper(orig: &Rc<NodeWrapper>, replacement_children: Option<Vec<Rc<NodeWrapper>>>) -> Rc<NodeWrapper> {
    let node = orig.node.clone_node();
    let children = match replacement_children {
        Some(repl) => {
            // Mirror upstream NodeWrapper(other, children) ctor: detach and
            // re-attach with the new child set.
            node.remove_all_children();
            for c in &repl {
                node.add_child(&c.node);
            }
            repl
        }
        None => orig.children.clone(),
    };
    Rc::new(NodeWrapper {
        node,
        children,
        id: orig.id + 10000,
    })
}

#[test]
fn changing_sibling_height_does_not_clone_neighbors() {
    let config = yoga::config::new_config();
    let cloned: Rc<RefCell<Vec<usize>>> = Rc::new(RefCell::new(Vec::new()));
    {
        let cl = cloned.clone();
        config.borrow_mut().set_clone_node_callback(move |old, _owner, _idx| {
            cl.borrow_mut().push(old.context());
            None
        });
    }

    // <ScrollView>
    //   <View id="Sibling" height=1 />
    //   <View id="A" height=1>
    //     <View id="B"><View id="C"><View id="D" /></View></View>
    //   </View>
    // </ScrollView>
    let sibling = make(&config, 1, vec![]);
    sibling.node.set_style_height(1.0);

    let d = make(&config, 5, vec![]);
    let c = make(&config, 4, vec![d.clone()]);
    let b = make(&config, 3, vec![c.clone()]);
    let a = make(&config, 2, vec![b.clone()]);
    a.node.set_style_height(1.0);

    let scroll_content_view = make(&config, 6, vec![sibling.clone(), a.clone()]);
    scroll_content_view.node.set_style_position_type(PositionType::Absolute);

    let scroll_view = make(&config, 7, vec![scroll_content_view.clone()]);
    scroll_view.node.set_style_width(100.0);
    scroll_view.node.set_style_height(100.0);

    cloned.borrow_mut().clear();
    scroll_view.node.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);
    assert!(cloned.borrow().is_empty(), "no clones expected on first layout");

    // Make a sibling clone with a new height, swap into a cloned content view.
    let sibling_prime = make(&config, 8, vec![]);
    sibling_prime.node.set_style_height(2.0);

    let scroll_content_view_prime =
        clone_wrapper(&scroll_content_view, Some(vec![sibling_prime, a.clone()]));
    let scroll_view_prime = clone_wrapper(&scroll_view, Some(vec![scroll_content_view_prime]));

    cloned.borrow_mut().clear();
    scroll_view_prime.node.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    // We should only need to clone the `a` node (id=2).
    assert_eq!(1, cloned.borrow().len(), "expected exactly one clone, got {:?}", cloned.borrow());
    assert_eq!(2, cloned.borrow()[0]);
}

#[test]
fn clone_leaf_display_contents_node() {
    let config = yoga::config::new_config();
    let cloned: Rc<RefCell<Vec<usize>>> = Rc::new(RefCell::new(Vec::new()));
    {
        let cl = cloned.clone();
        config.borrow_mut().set_clone_node_callback(move |old, _owner, _idx| {
            cl.borrow_mut().push(old.context());
            None
        });
    }

    // <View id="A"><View id="B" display=contents /></View>
    let b = make(&config, 1, vec![]);
    let a = make(&config, 2, vec![b.clone()]);
    b.node.set_style_display(Display::Contents);

    cloned.borrow_mut().clear();
    a.node.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);
    assert!(cloned.borrow().is_empty(), "no clones expected on first layout");

    let a_prime = clone_wrapper(&a, Some(vec![b.clone()]));

    cloned.borrow_mut().clear();
    a_prime.node.calculate_layout(100.0, 100.0, Direction::LTR);

    // We should clone `b` (id=1).
    assert_eq!(1, cloned.borrow().len(), "expected exactly one clone, got {:?}", cloned.borrow());
    assert_eq!(1, cloned.borrow()[0]);
}
