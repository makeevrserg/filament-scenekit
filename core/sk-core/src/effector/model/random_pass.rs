use crate::effector::model::RandomFrame;
use crate::manifest::model::Random;

pub(crate) struct RandomPass<'a> {
    pub(crate) random: &'a Random,
    pub(crate) mask: u32,
    pub(crate) frame: RandomFrame,
}
