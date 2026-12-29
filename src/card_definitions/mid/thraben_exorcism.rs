pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Union(&[
            TargetRule::Filtered {
                base: &object(0),
                predicate: &TargetPredicate::Subtype("Spirit"),
            },
            TargetRule::Filtered {
                base: &TargetRule::CREATURE,
                predicate: &TargetPredicate::HasDisturb,
            },
            object(32),
        ])),
        &[Instruction::Exile],
    ),
    ..CardRules::EMPTY
};
