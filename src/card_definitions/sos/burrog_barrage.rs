// Whole-card typed Oracle behavior; complete XMage source pinned beside this file.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Groups(&[
            TargetSpec::one(TargetRule::YOUR_CREATURE),
            TargetSpec::up_to(1, TargetRule::OPPOSING_CREATURE),
        ]),
        &[
            Instruction::IfAnotherInstantSorceryCast { skip: 1 },
            Instruction::grow(Subject::Targets, 1, 0),
            Instruction::power_damage(&[0], 1),
        ],
    ),
    ..CardRules::EMPTY
};
