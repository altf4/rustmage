pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode {
            text: "Counter an artifact or enchantment spell and exile it",
            targets: one(TargetRule::spell(ARTIFACT_KIND | ENCHANTMENT_KIND)),
            program: &[Instruction::CounterExile],
        },
        SpellMode {
            text: "Counter an activated or triggered ability",
            targets: one(TargetRule::ABILITY),
            program: &[Instruction::Counter],
        },
    ]),

    ..CardRules::EMPTY
};
