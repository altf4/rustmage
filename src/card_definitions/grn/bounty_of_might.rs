// Typed rules from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Groups(&[
            TargetSpec::one(TargetRule::Creature),
            TargetSpec::one(TargetRule::Creature),
            TargetSpec::one(TargetRule::Creature),
        ]),
        &[
            Instruction::GrowTargetGroup {
                group: 0,
                power: 3,
                toughness: 3,
            },
            Instruction::GrowTargetGroup {
                group: 1,
                power: 3,
                toughness: 3,
            },
            Instruction::GrowTargetGroup {
                group: 2,
                power: 3,
                toughness: 3,
            },
        ],
    ),
    ..CardRules::EMPTY
};
