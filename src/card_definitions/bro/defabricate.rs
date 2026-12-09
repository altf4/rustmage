pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode {
            text: "Counter an artifact or enchantment spell and exile it",
            targets: one(TargetRule::SpellKinds {
                kinds: 16 | 32,
                excluded: 0,
            }),
            program: &[Instruction::CounterExile],
        },
        SpellMode {
            text: "Counter an activated or triggered ability",
            targets: one(TargetRule::Ability),
            program: &[Instruction::Counter],
        },
    ]),

    ..CardRules::EMPTY
};
