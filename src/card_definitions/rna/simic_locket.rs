const fn hybrid(alternate: u32) -> ManaCost {
    let mut colored = [0; 6];
    colored[4] = 4 - alternate;
    colored[1] = alternate;
    ManaCost {
        generic: 0,
        colored,
    }
}

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[
        ActivatedAbility::tap_for_colors::<{ colors::BLUE | colors::GREEN }>(),
        ActivatedAbility::untargeted(
            ActivationCost {
                alternatives: &[hybrid(1), hybrid(2), hybrid(3), hybrid(4)],
                tap: true,
                sacrifice: true,
                ..ActivationCost::mana(ManaCost {
                    generic: 0,
                    colored: hybrid(0).colored,
                })
            },
            &[Instruction::draw(2)],
        ),
    ],
    ..CardRules::EMPTY
};
