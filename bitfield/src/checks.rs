pub trait TotalSizeIsMultipleOfEightBits {
    fn check() {}
}

pub struct ZeroMod8;
pub struct OneMod8;
pub struct TwoMod8;
pub struct ThreeMod8;
pub struct FourMod8;
pub struct FiveMod8;
pub struct SixMod8;
pub struct SevenMod8;

impl TotalSizeIsMultipleOfEightBits for ZeroMod8 {
    fn check() {}
}

pub trait Mod8 {
    type Output;
}

impl Mod8 for [(); 0] {
    type Output = ZeroMod8;
}
impl Mod8 for [(); 1] {
    type Output = OneMod8;
}
impl Mod8 for [(); 2] {
    type Output = TwoMod8;
}
impl Mod8 for [(); 3] {
    type Output = ThreeMod8;
}
impl Mod8 for [(); 4] {
    type Output = FourMod8;
}
impl Mod8 for [(); 5] {
    type Output = FiveMod8;
}
impl Mod8 for [(); 6] {
    type Output = SixMod8;
}
impl Mod8 for [(); 7] {
    type Output = SevenMod8;
}

pub trait DiscriminantInRange {
    fn check() {}
}

pub struct True;
pub struct False;

impl DiscriminantInRange for True {
    fn check() {}
}

pub trait CheckDiscriminantInRange {
    type Output;
}

impl CheckDiscriminantInRange for [(); 1] {
    type Output = True;
}

impl CheckDiscriminantInRange for [(); 0] {
    type Output = False;
}
