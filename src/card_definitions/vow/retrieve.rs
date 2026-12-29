pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Groups(&[
            TargetSpec::up_to(1, TargetRule::in_your_graveyard(CREATURE_KIND)),
            TargetSpec::up_to(
                1,
                TargetRule::Filtered {
                    base: &TargetRule::in_your_graveyard(PERMANENT_KINDS),
                    predicate: &TargetPredicate::WithoutKinds(CREATURE_KIND),
                },
            ),
        ]),
        &[
            Instruction::all_targets(TargetMove::Hand),
            Instruction::ExileResolvingSpell,
        ],
    ),
    ..CardRules::EMPTY
};
