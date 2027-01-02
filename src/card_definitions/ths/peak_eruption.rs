pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Filtered {
            base: &TargetRule::LAND,
            predicate: &TargetPredicate::Subtype("Mountain"),
        }),
        &[Instruction::DESTROY, Instruction::DamageTargetController(3)],
    ),
    ..CardRules::EMPTY
};
