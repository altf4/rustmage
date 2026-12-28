pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 3),
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::SelfEnters,
            targets: TargetPlan::NONE,
            program: &[Instruction::Exploit],
        },
        TriggeredAbility {
            condition: TriggerCondition::SelfExploits,
            targets: one(TargetRule::Player {
                opponent_only: true,
            }),
            program: &[
                Instruction::LoseLife(PlayerSet::Targeted, 2),
                Instruction::GainLife(PlayerSet::Controller, 2),
            ],
        },
    ],
    ..CardRules::EMPTY
};
