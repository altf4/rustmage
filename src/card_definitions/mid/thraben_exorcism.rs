pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Union(&[
            TargetRule::Filtered {
                base: &TargetRule::PERMANENT,
                predicate: &TargetPredicate::Subtype("Spirit"),
            },
            TargetRule::Filtered {
                base: &TargetRule::CREATURE,
                predicate: &TargetPredicate::HasDisturb,
            },
            TargetRule::ENCHANTMENT,
        ])),
        &[Instruction::EXILE],
    ),
    ..CardRules::EMPTY
};
