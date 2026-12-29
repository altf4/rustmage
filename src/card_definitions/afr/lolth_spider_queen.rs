pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::BattlefieldDeparture(DepartureRule::YOUR_CREATURE_DIES),
        &[Instruction::put_counters(
            Subject::Source,
            CounterKind::Loyalty,
            1,
        )],
    )],
    activated: &[
        ActivatedAbility {
            sorcery: true,
            ..ActivatedAbility::untargeted(
                ActivationCost::loyalty(0),
                &[Instruction::draw(1), Instruction::lose_life(1)],
            )
        },
        ActivatedAbility {
            sorcery: true,
            ..ActivatedAbility::untargeted(
                ActivationCost::loyalty(-3),
                &[Instruction::create_tokens(Card::from_catalogue_id(8685), 2)],
            )
        },
        ActivatedAbility {
            sorcery: true,
            ..ActivatedAbility::untargeted(
                ActivationCost::loyalty(-8),
                &[Instruction::CreateEmblem(Card::from_catalogue_id(8690))],
            )
        },
    ],
    extras: &CardExtras {
        starting_loyalty: 4,
        ..CardExtras::EMPTY
    },

    ..CardRules::EMPTY
};
