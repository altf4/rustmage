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
            TargetSpec::up_to(2, TargetRule::in_your_graveyard(2)),
        ]),
        &[
            Instruction::SelectGroup(0),
            Instruction::ReturnToHand,
            Instruction::SelectGroup(1),
            Instruction::ReturnTargets(ReturnSpec::OWNER.tapped()),
        ],
    ),
    ..CardRules::EMPTY
};
