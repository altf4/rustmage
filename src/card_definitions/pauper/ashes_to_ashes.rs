pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Single(TargetSpec {
            rule: TargetRule::Filtered {
                base: &TargetRule::Creature,
                predicate: &TargetPredicate::WithoutKinds(16),
            },
            min: 2,
            max: 2,
        }),
        &[
            Instruction::Exile,
            Instruction::damage_players(PlayerSet::Controller, 5),
        ],
    ),
    ..CardRules::EMPTY
};
