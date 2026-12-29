pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode::untargeted(
            "Name a spell",
            &[
                Instruction::ChooseCardName { nonland: true },
                Instruction::ProhibitOpponentsCastingChosenNameUntilNextTurn,
            ],
        ),
        SpellMode {
            text: "Restrict a permanent",
            targets: one(TargetRule::NONLAND_PERMANENT),
            program: &[
                Instruction::PreventTargetAttackAndBlockUntilNextTurn,
                Instruction::PreventTargetActivationsUntilNextTurn,
            ],
        },
    ]),
    ..CardRules::EMPTY
};
