const fn hybrid(white: u32, black: u32) -> ManaCost {
    ManaCost {
        colored: [white, 0, black, 0, 0, 0],
        generic: 0,
    }
}
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[
        ActivatedAbility::tap_for_colors::<{ colors::WHITE | colors::BLACK }>(),
        ActivatedAbility::untargeted(
            ActivationCost {
                alternatives: &[hybrid(3, 1), hybrid(2, 2), hybrid(1, 3), hybrid(0, 4)],
                sacrifice: true,
                ..ActivationCost::mana_and_tap(ManaCost::with_symbols(0, &[ChoiceColor::White; 4]))
            },
            &[Instruction::draw(2)],
        ),
    ],
    ..CardRules::EMPTY
};
