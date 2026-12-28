pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Filtered {
            base: &object(0),
            predicate: &TargetPredicate::Subtype("Spirit"),
        }),
        &[Instruction::Destroy],
    ),
    ..CardRules::EMPTY
};
