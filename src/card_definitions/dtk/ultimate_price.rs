pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Filtered {
            base: &TargetRule::CREATURE,
            predicate: &TargetPredicate::ColorCount(ColorCount::Exactly(1)),
        }),
        &[Instruction::DESTROY],
    ),

    ..CardRules::EMPTY
};
