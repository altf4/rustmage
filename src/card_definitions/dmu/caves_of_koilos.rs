pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Land,
    activated: &[
        ActivatedAbility::TAP_COLORLESS,
        ActivatedAbility::tap(&[
            Instruction::AddMana(ManaProduction::Choice {
                mask: colors::WHITE | colors::BLACK,
                amount: 1,
            }),
            Instruction::damage_players(PlayerSet::Controller, 1),
        ]),
    ],
    ..CardRules::EMPTY
};
