pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Union(&[
            object(16 | 32),
            TargetRule::Filtered {
                base: &TargetRule::Creature,
                predicate: &TargetPredicate::Keyword(Keywords::FLYING),
            },
        ])),
        &[Instruction::Exile],
    ),
    ..CardRules::EMPTY
};
