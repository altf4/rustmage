pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode {
            text: "Counter target blue spell.",
            targets: one(TargetRule::SpellCharacteristics {
                colors: 2,
                min_mana: 0,
                max_mana: u64::MAX,
            }),
            program: &[Instruction::Counter],
        },
        SpellMode {
            text: "Destroy target blue permanent.",
            targets: one(TargetRule::Filtered {
                base: &object(0),
                predicate: &TargetPredicate::Colors(2),
            }),
            program: &[Instruction::Destroy],
        },
    ]),
    ..CardRules::EMPTY
};
