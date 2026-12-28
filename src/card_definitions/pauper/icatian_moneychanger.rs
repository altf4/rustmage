pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(0, 2),

    extras: &CardExtras {
        fixed_entry_counters: &[(CounterKind::Credit, 3)],
        ..CardExtras::EMPTY
    },
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::SelfEnters,
            targets: TargetPlan::NONE,
            program: &[Instruction::damage_players(PlayerSet::Controller, 3)],
        },
        TriggeredAbility {
            condition: TriggerCondition::AtStep {
                step: TriggerStep::Upkeep,
                relation: CastRelation::You,
                guard: StepGuard::Always,
            },
            targets: TargetPlan::NONE,
            program: &[Instruction::put_counters(
                Subject::Source,
                CounterKind::Credit,
                1,
            )],
        },
    ],

    activated: &[ActivatedAbility {
        origin: ActivationOrigin::Battlefield,
        guard: ActivationGuard::OwnUpkeep,
        cost: ActivationCost {
            sacrifice: true,
            ..ActivationCost::ZERO
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::GainLife(
            PlayerSet::Controller,
            AmountValue::SourceCounterQuantity(CounterKind::Credit),
        )],
        sorcery: false,
        cycling: false,
        exhaust: false,
        once_per_turn: false,
    }],
    ..CardRules::EMPTY
};
