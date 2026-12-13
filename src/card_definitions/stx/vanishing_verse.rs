pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Filtered {
            base: &object(0),
            predicate: &TargetPredicate::ColorCount(ColorCount::Exactly(1)),
        }),
        &[Instruction::Exile],
    ),
    ..CardRules::EMPTY
};
