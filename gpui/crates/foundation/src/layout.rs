use gpui_kit::{Length, Refineable as _, StyleRefinement, Styled};

use crate::Space;

/// Layout-only style a component accepts from its caller.
///
/// Holds a [`StyleRefinement`] that only [`Layout`] methods write to, so a component can apply it to
/// its root element without letting callers change colors, type, padding, radius or shadows.
#[derive(Clone, Default)]
pub struct LayoutStyle(StyleRefinement);

impl LayoutStyle {
    /// Applies the caller's layout to a component's root element.
    pub fn apply<E: Styled>(&self, mut element: E) -> E {
        element.style().refine(&self.0);
        element
    }

    fn edit(&mut self, f: impl FnOnce(Builder) -> Builder) {
        let builder = Builder(std::mem::take(&mut self.0));
        self.0 = f(builder).0;
    }
}

/// GPUI's [`Styled`] builder methods, used internally so [`Layout`] doesn't duplicate their logic.
struct Builder(StyleRefinement);

impl Styled for Builder {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.0
    }
}

macro_rules! layout_methods {
    ($( $(#[$doc:meta])* $name:ident ),* $(,)?) => {
        $(
            $(#[$doc])*
            fn $name(mut self) -> Self {
                self.layout_style().edit(|b| b.$name());
                self
            }
        )*
    };
}

/// Where a component sits and how big it is: the only styling a caller may apply to a kit component.
///
/// Colors, typography, padding, radius, borders and shadows belong to the component and are chosen
/// through its props (`variant`, `tone`, `size`, ...). Width, flex behavior, margin and position belong
/// to the caller, because they depend on where the component is used.
pub trait Layout: Sized {
    /// The component's layout style, applied to its root element with [`LayoutStyle::apply`].
    fn layout_style(&mut self) -> &mut LayoutStyle;

    fn w(mut self, width: impl Into<Length>) -> Self {
        self.layout_style().edit(|b| b.w(width.into()));
        self
    }
    fn h(mut self, height: impl Into<Length>) -> Self {
        self.layout_style().edit(|b| b.h(height.into()));
        self
    }
    fn min_w(mut self, width: impl Into<Length>) -> Self {
        self.layout_style().edit(|b| b.min_w(width.into()));
        self
    }
    fn max_w(mut self, width: impl Into<Length>) -> Self {
        self.layout_style().edit(|b| b.max_w(width.into()));
        self
    }
    fn min_h(mut self, height: impl Into<Length>) -> Self {
        self.layout_style().edit(|b| b.min_h(height.into()));
        self
    }
    fn max_h(mut self, height: impl Into<Length>) -> Self {
        self.layout_style().edit(|b| b.max_h(height.into()));
        self
    }
    fn flex_basis(mut self, basis: impl Into<Length>) -> Self {
        self.layout_style().edit(|b| b.flex_basis(basis.into()));
        self
    }
    /// Take up remaining space along the parent's main axis.
    fn flex_grow(mut self) -> Self {
        self.layout_style().edit(|b| b.flex_grow(1.));
        self
    }
    fn top(mut self, top: impl Into<Length>) -> Self {
        self.layout_style().edit(|b| b.top(top.into()));
        self
    }
    fn right(mut self, right: impl Into<Length>) -> Self {
        self.layout_style().edit(|b| b.right(right.into()));
        self
    }
    fn bottom(mut self, bottom: impl Into<Length>) -> Self {
        self.layout_style().edit(|b| b.bottom(bottom.into()));
        self
    }
    fn left(mut self, left: impl Into<Length>) -> Self {
        self.layout_style().edit(|b| b.left(left.into()));
        self
    }
    /// Outer spacing on all sides, from the spacing scale.
    fn m(mut self, space: Space) -> Self {
        self.layout_style().edit(|b| b.m(space.px()));
        self
    }
    fn mx(mut self, space: Space) -> Self {
        self.layout_style().edit(|b| b.mx(space.px()));
        self
    }
    fn my(mut self, space: Space) -> Self {
        self.layout_style().edit(|b| b.my(space.px()));
        self
    }
    fn mt(mut self, space: Space) -> Self {
        self.layout_style().edit(|b| b.mt(space.px()));
        self
    }
    fn mb(mut self, space: Space) -> Self {
        self.layout_style().edit(|b| b.mb(space.px()));
        self
    }
    fn ml(mut self, space: Space) -> Self {
        self.layout_style().edit(|b| b.ml(space.px()));
        self
    }
    fn mr(mut self, space: Space) -> Self {
        self.layout_style().edit(|b| b.mr(space.px()));
        self
    }

    layout_methods! {
        w_full, h_full, size_full, min_w_0, min_h_0,
        /// Grow and shrink from a zero basis, sharing space evenly with siblings.
        flex_1,
        flex_shrink_0, flex_none,
        self_start, self_center, self_end, self_stretch,
        relative, absolute, inset_0,
    }
}
