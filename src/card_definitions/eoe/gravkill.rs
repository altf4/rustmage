pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Union(&[
            TargetRule::CREATURE,
            TargetRule::Filtered {
                base: &TargetRule::PERMANENT,
                predicate: &TargetPredicate::Subtype("Spacecraft"),
            },
        ])),
        &[Instruction::EXILE],
    ),
    ..CardRules::EMPTY
};
