pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Union(&[
            TargetRule::Filtered {
                base: &TargetRule::PERMANENT,
                predicate: &TargetPredicate::Subtype("Spirit"),
            },
            TargetRule::ENCHANTMENT,
        ])),
        &[Instruction::DESTROY],
    ),
    ..CardRules::EMPTY
};
