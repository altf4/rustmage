pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Filtered {
            base: &TargetRule::CREATURE,
            predicate: &TargetPredicate::Attacking,
        }),
        &[
            Instruction::PreventDamageFromTargetsThisTurn { combat_only: true },
            Instruction::draw(1),
        ],
    ),
    ..CardRules::EMPTY
};
