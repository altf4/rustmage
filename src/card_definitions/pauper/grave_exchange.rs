pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Groups(&[
            TargetSpec::one(TargetRule::in_your_graveyard(CREATURE_KIND)),
            TargetSpec::one(TargetRule::PLAYER),
        ]),
        &[
            Instruction::RETURN_TO_HAND,
            Instruction::SelectGroup(1),
            Instruction::sacrifice(PlayerSet::Targeted, SacrificeFilter::CREATURE, 1),
        ],
    ),
    ..CardRules::EMPTY
};
