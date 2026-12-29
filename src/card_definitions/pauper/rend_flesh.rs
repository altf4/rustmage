pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Filtered {
            base: &TargetRule::CREATURE,
            predicate: &TargetPredicate::WithoutSubtype("Spirit"),
        }),
        &[Instruction::Destroy],
    ),
    ..CardRules::EMPTY
};
