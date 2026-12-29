pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(0, 2),

    extras: &CardExtras {
        fixed_entry_counters: &[(CounterKind::Credit, 3)],
        ..CardExtras::EMPTY
    },
    triggers: &[
        TriggeredAbility::enters(&[Instruction::damage_players(PlayerSet::Controller, 3)]),
        TriggeredAbility::untargeted(
            TriggerCondition::YOUR_UPKEEP,
            &[Instruction::put_counters(
                Subject::Source,
                CounterKind::Credit,
                1,
            )],
        ),
    ],

    activated: &[ActivatedAbility {
        guard: ActivationGuard::OwnUpkeep,
        ..ActivatedAbility::untargeted(
            ActivationCost::ZERO.with_self_sacrifice(),
            &[Instruction::GainLife(
                PlayerSet::Controller,
                AmountValue::SourceCounterQuantity(CounterKind::Credit),
            )],
        )
    }],
    ..CardRules::EMPTY
};
