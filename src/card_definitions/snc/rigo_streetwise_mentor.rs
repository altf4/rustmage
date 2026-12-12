pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::AttackPlayerOrPlaneswalkerWithPowerAtMost(1),
        targets: TargetPlan::NONE,
        program: &[Instruction::Draw(PlayerSet::Controller, 1)],
    }],
    extras: &CardExtras {
        cost_alternatives: &[
            ManaCost {
                generic: 0,
                colored: [2, 0, 0, 0, 1, 0],
            },
            ManaCost {
                generic: 0,
                colored: [1, 1, 0, 0, 1, 0],
            },
            ManaCost {
                generic: 0,
                colored: [3, 0, 0, 0, 0, 0],
            },
        ],
        fixed_entry_counters: &[(CounterKind::Shield, 1)],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
