//! GPUI renders descendants lazily in request_layout. Keep the same palette active
//! through prepaint and paint too, and restore it when returning to a sibling.
use gpui_kit::{
    AnyElement, App, Bounds, Element, ElementId, GlobalElementId, InspectorElementId, IntoElement, LayoutId, Pixels,
    Window, WindowId,
};
use std::cell::Cell;

thread_local! {static ACTIVE:Cell<Option<(WindowId,usize)>>=const{Cell::new(None)};}
pub(crate) fn current(w: &Window) -> usize {
    ACTIVE.get().filter(|(id, _)| *id == w.window_handle().window_id()).map_or(0, |(_, i)| i)
}
struct Restore(Option<(WindowId, usize)>);
impl Drop for Restore {
    fn drop(&mut self) {
        ACTIVE.set(self.0)
    }
}
struct Scope(usize, AnyElement);
impl Scope {
    fn enter(&self, w: &Window) -> Restore {
        Restore(ACTIVE.replace(Some((w.window_handle().window_id(), self.0))))
    }
}
pub(crate) fn wrap(layer: usize, child: impl IntoElement) -> AnyElement {
    Scope(layer, child.into_any_element()).into_any_element()
}
impl Element for Scope {
    type RequestLayoutState = ();
    type PrepaintState = ();
    fn id(&self) -> Option<ElementId> {
        None
    }
    fn source_location(&self) -> Option<&'static core::panic::Location<'static>> {
        None
    }
    fn request_layout(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        w: &mut Window,
        cx: &mut App,
    ) -> (LayoutId, ()) {
        let _scope = self.enter(w);
        (self.1.request_layout(w, cx), ())
    }
    fn prepaint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        _: Bounds<Pixels>,
        _: &mut (),
        w: &mut Window,
        cx: &mut App,
    ) {
        let _scope = self.enter(w);
        self.1.prepaint(w, cx);
    }
    fn paint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        _: Bounds<Pixels>,
        _: &mut (),
        _: &mut (),
        w: &mut Window,
        cx: &mut App,
    ) {
        let _scope = self.enter(w);
        self.1.paint(w, cx);
    }
}
