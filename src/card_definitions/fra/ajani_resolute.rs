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
        ActivatedAbility {
            sorcery: true,
            ..ActivatedAbility::untargeted(ActivationCost::loyalty(0), &[Instruction::gain_life(1)])
        },
        ActivatedAbility {
            sorcery: true,
            ..ActivatedAbility::untargeted(
                ActivationCost::loyalty(-4),
                &[Instruction::create_tokens(Card(5462), 1)],
            )
        },
        ActivatedAbility {
            sorcery: true,
            ..ActivatedAbility::untargeted(
                ActivationCost::loyalty(-10),
                &[Instruction::CreateEmblem(Card(5463))],
            )
        },
    ],
    ..CardRules::EMPTY
};
