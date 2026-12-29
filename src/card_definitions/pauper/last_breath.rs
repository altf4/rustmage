pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Filtered {
            base: &TargetRule::CREATURE,
            predicate: &TargetPredicate::PowerAtMost(2),
        }),
        &[
            Instruction::Exile,
            Instruction::GainLife(PlayerSet::TargetController, AmountValue::Fixed(4)),
        ],
    ),
    ..CardRules::EMPTY
};
