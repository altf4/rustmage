pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Union(&[
            TargetRule::Filtered {
                base: &object(0),
                predicate: &TargetPredicate::Subtype("Spirit"),
            },
            object(32),
        ])),
        &[Instruction::Destroy],
    ),
    ..CardRules::EMPTY
};
