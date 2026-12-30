pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Union(&[
            TargetRule::ARTIFACT_OR_ENCHANTMENT,
            TargetRule::Filtered {
                base: &TargetRule::CREATURE,
                predicate: &TargetPredicate::PowerAtLeast(4),
            },
        ])),
        &[Instruction::EXILE],
    ),
    ..CardRules::EMPTY
};
