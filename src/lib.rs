#[allow(dead_code)]
mod deckard_control {
    include!(concat!(env!("OUT_DIR"), "/package.rs"));
}

#[cfg(feature = "reactor")]
mod buttons;
#[cfg(feature = "reactor")]
mod clock;
#[cfg(feature = "folds")]
mod draw;
#[cfg(feature = "folds")]
mod folds;
#[cfg(feature = "reactor")]
mod gather;
#[cfg(feature = "reactor")]
mod reactor;
#[cfg(feature = "reactor")]
mod rows;
#[cfg(feature = "reactor")]
mod zone;

#[cfg(feature = "folds")]
mozaic_fold::fold!(folds::Control, deckard_control);
#[cfg(feature = "reactor")]
mozaic_reactor::reactor!(reactor::Control, deckard_control);
