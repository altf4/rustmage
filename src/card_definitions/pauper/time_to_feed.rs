pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Groups(&[
            TargetSpec::one(TargetRule::OPPOSING_CREATURE),
            TargetSpec::one(TargetRule::YOUR_CREATURE),
        ]),
        &[
            Instruction::TriggerWhenTargetDiesThisTurn(0),
            Instruction::Fight {
                source: 1,
                recipient: 0,
            },
        ],
    ),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::Reflexive,
        targets: TargetPlan::NONE,
        program: &[Instruction::gain_life(3)],
    }],
    ..CardRules::EMPTY
};
