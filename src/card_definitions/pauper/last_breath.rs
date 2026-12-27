pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Filtered {
            base: &TargetRule::Creature,
            predicate: &TargetPredicate::PowerAtMost(2),
        }),
        &[
            Instruction::Exile,
            Instruction::GainLife(PlayerSet::TargetController, 4),
        ],
    ),
    ..CardRules::EMPTY
};
