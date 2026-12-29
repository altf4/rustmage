// Direct typed behavior from complete Oracle and pinned XMage implementations.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    extras: &CardExtras {
        starting_loyalty: 6,
        ..CardExtras::EMPTY
    },
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::BattlefieldDeparture(DepartureRule::YOUR_CREATURE_DIES),
        &[Instruction::draw(1)],
    )],
    activated: &[
        ActivatedAbility {
            sorcery: true,
            ..ActivatedAbility::untargeted(
                ActivationCost::loyalty(1),
                &[Instruction::create_tokens(Card(5258), 1)],
            )
        },
        ActivatedAbility {
            sorcery: true,
            ..ActivatedAbility::untargeted(
                ActivationCost::loyalty(-4),
                &[Instruction::sacrifice(
                    PlayerSet::Each,
                    SacrificeFilter::CREATURE,
                    2,
                )],
            )
        },
        ActivatedAbility {
            sorcery: true,
            ..ActivatedAbility::untargeted(
                ActivationCost::loyalty(-9),
                &[Instruction::KeepOneOfEachPermanentType],
            )
        },
    ],
    ..CardRules::EMPTY
};
