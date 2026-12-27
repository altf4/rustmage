pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Union(&[
            object(48),
            TargetRule::Filtered {
                base: &TargetRule::Creature,
                predicate: &TargetPredicate::Keyword(Keywords::FLYING),
            },
        ])),
        &[Instruction::Destroy, Instruction::Scry(1)],
    ),
    ..CardRules::EMPTY
};
