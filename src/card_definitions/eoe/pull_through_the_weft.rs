pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Groups(&[
            TargetSpec::up_to(
                2,
                TargetRule::Object(ObjectTarget {
                    kinds: PERMANENT_KINDS,
                    nonland: true,
                    ..ObjectTarget::YOUR_GRAVEYARD
                }),
            ),
            TargetSpec::up_to(2, TargetRule::in_your_graveyard(LAND_KIND)),
        ]),
        &[
            Instruction::SelectGroup(0),
            Instruction::RETURN_TO_HAND,
            Instruction::SelectGroup(1),
            Instruction::return_targets(ReturnSpec::OWNER.tapped()),
        ],
    ),
    ..CardRules::EMPTY
};
