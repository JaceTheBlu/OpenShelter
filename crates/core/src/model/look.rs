//! The appearance of a resident (GAME_RULES § 14.2): indexes into the lists of the packs.

use serde::{Deserialize, Serialize};

use crate::ids::ResidentId;
use crate::model::Sex;

/// Hair colours and outfit colours a newcomer takes its own among: the first ones of the lists
/// of the packs. Also the values every resident had before the appearance was saved.
const FIRST_HAIR_COLORS: u32 = 5;
const FIRST_OUTFIT_COLORS: u32 = 6;

/// What a resident looks like. Each index points into the list of the same name of
/// `appearance.json`; the display wraps one that is past the end.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Look {
    /// Hair style, among those of the sex of the resident.
    pub hair_style: u8,
    /// Colour of the hair.
    pub hair_color: u8,
    /// Colour of the clothes.
    pub outfit_color: u8,
    /// Beard; only a man has one.
    pub beard: bool,
}

impl Look {
    /// The appearance of a newcomer, drawn from its identifier without random draw: women
    /// alternate between the first two hair styles, one man in three has a beard.
    #[must_use]
    pub fn initial(id: ResidentId, sex: Sex) -> Self {
        let female = matches!(sex, Sex::Female);
        let small = |value: u32| u8::try_from(value).unwrap_or(0);
        Self {
            hair_style: if female { small(id.0 % 2) } else { 0 },
            hair_color: small(id.0.wrapping_mul(3) % FIRST_HAIR_COLORS),
            outfit_color: small(id.0 % FIRST_OUTFIT_COLORS),
            beard: !female && id.0.is_multiple_of(3),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_first_look_follows_the_identifier() {
        let look = |id, sex| Look::initial(ResidentId(id), sex);
        let expected = |hair_style, hair_color, outfit_color, beard| Look {
            hair_style,
            hair_color,
            outfit_color,
            beard,
        };
        assert_eq!(look(3, Sex::Female), expected(1, 4, 3, false));
        assert_eq!(look(3, Sex::Male), expected(0, 4, 3, true));
        assert_eq!(look(8, Sex::Female), expected(0, 4, 2, false));
        assert_eq!(look(7, Sex::Male), expected(0, 1, 1, false));
    }
}
