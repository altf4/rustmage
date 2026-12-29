pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Groups(&[
            TargetSpec::up_to(1, TargetRule::in_your_graveyard(1)),
            TargetSpec::up_to(
                1,
                TargetRule::Filtered {
                    base: &TargetRule::in_your_graveyard(PERMANENT_KINDS),
                    predicate: &TargetPredicate::WithoutKinds(1),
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
