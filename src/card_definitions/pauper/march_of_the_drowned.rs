pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode {
            text: "Return target creature card from your graveyard to your hand.",
            targets: one(TargetRule::in_your_graveyard(1)),
            program: &[Instruction::RETURN_TO_HAND],
        },
        SpellMode {
            text: "Return two target Pirate cards from your graveyard to your hand.",
            targets: TargetPlan::Single(TargetSpec {
                rule: TargetRule::Filtered {
                    base: &TargetRule::in_your_graveyard(0),
                    predicate: &TargetPredicate::Subtype("Pirate"),
                },
                min: 2,
                max: 2,
            }),
            program: &[Instruction::RETURN_TO_HAND],
        },
    ]),
    ..CardRules::EMPTY
};
