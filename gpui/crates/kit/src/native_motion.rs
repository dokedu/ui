//! Compositor-backed version of the shared overlay entrance. AppKit hosts
//! supply the trigger in the layer's local coordinates after final layout.
use crate::components::overlay::{ENTER_CURVE, POP_IN};
use objc2_foundation::{NSNumber, NSValue, ns_string};
use objc2_quartz_core::{
    CABasicAnimation, CALayer, CAMediaTiming, CAMediaTimingFunction, CATransform3D, NSValueCATransform3DAdditions,
    kCAFillModeBackwards,
};

/// Present a menu without mutating its model layer or native hit regions.
/// Both channels run on the compositor and finish at the layer's current state.
pub fn pop_in(layer: &CALayer, origin: [f64; 2], reduce_motion: bool) {
    let grow_key = ns_string!("dokedu.pop.scale");
    let fade_key = ns_string!("dokedu.pop.opacity");
    if reduce_motion {
        layer.removeAnimationForKey(grow_key);
        layer.removeAnimationForKey(fade_key);
        return;
    }
    let size = layer.bounds().size;
    let anchor = layer.anchorPoint();
    let scale = 0.96;
    let mut start = CATransform3D::new_scale(scale, scale, 1.);
    start.m41 = (1. - scale) * (origin[0] - size.width * anchor.x);
    start.m42 = (1. - scale) * (origin[1] - size.height * anchor.y);
    let [a, b, c, d] = ENTER_CURVE;
    let ease = CAMediaTimingFunction::functionWithControlPoints(a, b, c, d);
    let grow = CABasicAnimation::animationWithKeyPath(Some(ns_string!("transform")));
    let fade = CABasicAnimation::animationWithKeyPath(Some(ns_string!("opacity")));
    // SAFETY: the two NSValue types match the CALayer properties named above.
    unsafe {
        grow.setFromValue(Some(&NSValue::valueWithCATransform3D(start)));
        fade.setFromValue(Some(&NSNumber::numberWithFloat(0.)));
    }
    for (animation, key) in [(grow, grow_key), (fade, fade_key)] {
        // Core Animation can sample a newly attached layer just before the
        // animation starts. Hold the entrance pose instead of its final state.
        // SAFETY: this is QuartzCore's immutable, process-lifetime constant.
        animation.setFillMode(unsafe { kCAFillModeBackwards });
        animation.setDuration(POP_IN.as_secs_f64());
        animation.setTimingFunction(Some(&ease));
        layer.addAnimation_forKey(&animation, Some(key));
    }
}

#[test]
fn pop_in_preserves_layout_and_honors_reduced_motion() {
    let layer = CALayer::layer();
    let bounds = layer.bounds();
    let transform = layer.transform();
    pop_in(&layer, [5., 12.], false);
    for key in [ns_string!("dokedu.pop.scale"), ns_string!("dokedu.pop.opacity")] {
        // SAFETY: inspection only; a layer's installed animation must not be mutated.
        let animation = unsafe { layer.animationForKey(key) }.unwrap();
        assert_eq!(&*animation.fillMode(), unsafe { kCAFillModeBackwards });
        assert_eq!(animation.duration(), POP_IN.as_secs_f64());
    }
    assert_eq!(bounds, layer.bounds());
    assert_eq!(transform, layer.transform());
    assert_eq!(layer.opacity(), 1.);
    pop_in(&layer, [5., 12.], true);
    assert!(unsafe { layer.animationForKey(ns_string!("dokedu.pop.scale")) }.is_none());
    assert!(unsafe { layer.animationForKey(ns_string!("dokedu.pop.opacity")) }.is_none());
}
