const fn hybrid(white: u32, blue: u32) -> ManaCost {
    ManaCost {
        colored: [white, blue, 0, 0, 0, 0],
        generic: 0,
    }
}

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[
        ActivatedAbility::tap_for_colors::<{ colors::WHITE | colors::BLUE }>(),
        ActivatedAbility::untargeted(
            ActivationCost {
                alternatives: &[hybrid(3, 1), hybrid(2, 2), hybrid(1, 3), hybrid(0, 4)],
                sacrifice: true,
                ..ActivationCost::mana_and_tap(ManaCost {
                    generic: 0,
                    colored: hybrid(4, 0).colored,
                })
            },
            &[Instruction::draw(2)],
        ),
    ],
    ..CardRules::EMPTY
};
