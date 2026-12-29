// Complete pinned Oracle and XMage behavior; gated pending integration.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    extras: &CardExtras {
        starting_loyalty: 2,
        ..CardExtras::EMPTY
    },
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::LifeGained {
            first_only: false,
            own_turn: false,
        },
        &[Instruction::put_counters(
            Subject::Source,
            CounterKind::Loyalty,
            1,
        )],
    )],
    activated: &[
        ActivatedAbility::loyalty(0, TargetPlan::NONE, &[Instruction::gain_life(1)]),
        ActivatedAbility::loyalty(
            -4,
            TargetPlan::NONE,
            &[Instruction::create_tokens(Card(5462), 1)],
        ),
        ActivatedAbility::loyalty(
            -10,
            TargetPlan::NONE,
            &[Instruction::CreateEmblem(Card(5463))],
        ),
    ],
    ..CardRules::EMPTY
};
