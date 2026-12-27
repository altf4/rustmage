pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 4),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::NONE,
        program: &[Instruction::Modal(&[
            SpellMode {
                text: "Remove all counters from target creature and prevent new counters while Suncleanser remains",
                targets: one(TargetRule::Creature),
                program: &[
                    Instruction::RemoveAllCounters,
                    Instruction::PreventCountersOnTargetsWhileSourceRemains,
                ],
            },
            SpellMode {
                text: "Target opponent loses all counters and cannot gain counters while Suncleanser remains",
                targets: one(TargetRule::Player {
                    opponent_only: true,
                }),
                program: &[
                    Instruction::RemoveAllPlayerCounters(PlayerSet::Targeted),
                    Instruction::PreventCountersOnTargetsWhileSourceRemains,
                ],
            },
        ])],
    }],
    ..CardRules::EMPTY
};
