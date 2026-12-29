const GRAVE_CREATURE: TargetRule = TargetRule::in_your_graveyard(1);

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode {
            text: "One creature",
            targets: one(GRAVE_CREATURE),
            program: &[Instruction::RETURN_TO_HAND],
        },
        SpellMode {
            text: "Two creatures with a shared type",
            targets: TargetPlan::Single(TargetSpec {
                rule: TargetRule::Grouped {
                    base: &GRAVE_CREATURE,
                    constraint: TargetGroupConstraint::SharedCreatureType,
                },
                min: 2,
                max: 2,
            }),
            program: &[Instruction::RETURN_TO_HAND],
        },
    ]),
    ..CardRules::EMPTY
};
