// Put one sample exactly at the eye, and spend more slices on nearby air.
const AIR_RANGE=64.;
fn layer_distance_m(t:f32)->f32 {return t*t*AIR_RANGE;}
fn layer_fraction(d:f32)->f32 {return sqrt(clamp(d/AIR_RANGE,0.,1.));}
