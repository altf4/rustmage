pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode {
            text: "Destroy target red permanent.",
            targets: one(TargetRule::Filtered {
                base: &object(0),
                predicate: &TargetPredicate::Colors(8),
            }),
            program: &[Instruction::DESTROY],
        },
        SpellMode {
            text: "Return target Mountain to its owner's hand.",
            targets: one(TargetRule::Filtered {
                base: &object(0),
                predicate: &TargetPredicate::Subtype("Mountain"),
            }),
            program: &[Instruction::RETURN_TO_HAND],
        },
    ]),
    ..CardRules::EMPTY
};
