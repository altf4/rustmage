const TAP: ActivatedAbility =
    ActivatedAbility::tap_for_colors::<{ colors::BLACK | colors::GREEN }>();
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 1),
    activated: &[
        TAP,
        ActivatedAbility {
            program: &[Instruction::mill(PlayerSet::Controller, 2)],
            ..TAP
        },
    ],
    ..CardRules::EMPTY
};
