pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode {
            text: "Name a spell",
            targets: TargetPlan::NONE,
            program: &[
                Instruction::ChooseCardName { nonland: true },
                Instruction::ProhibitOpponentsCastingChosenNameUntilNextTurn,
            ],
        },
        SpellMode {
            text: "Restrict a permanent",
            targets: one(TargetRule::Object {
                zone: TargetZone::Battlefield,
                kinds: 0,
                relation: -1,
                other: false,
                nonland: true,
                tapped: false,
                min_mana: 0,
                max_mana: u32::MAX,
            }),
            program: &[
                Instruction::PreventTargetAttackAndBlockUntilNextTurn,
                Instruction::PreventTargetActivationsUntilNextTurn,
            ],
        },
    ]),
    ..CardRules::EMPTY
};
