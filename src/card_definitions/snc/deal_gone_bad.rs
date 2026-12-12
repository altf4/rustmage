// Typed implementation from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Groups(&[
            TargetSpec::one(TargetRule::Creature),
            TargetSpec::one(TargetRule::Player {
                opponent_only: false,
            }),
        ]),
        &[
            Instruction::GrowTargetGroup {
                group: 0,
                power: -3,
                toughness: -3,
            },
            Instruction::SelectGroup(1),
            Instruction::Mill(PlayerSet::Targeted, MillAmount::Fixed(3)),
        ],
    ),
    ..CardRules::EMPTY
};
