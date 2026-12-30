pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::exactly(
            2,
            TargetRule::Filtered {
                base: &TargetRule::CREATURE,
                predicate: &TargetPredicate::WithoutKinds(ARTIFACT_KIND),
            },
        ),
        &[
            Instruction::EXILE,
            Instruction::damage_players(PlayerSet::Controller, 5),
        ],
    ),
    ..CardRules::EMPTY
};
