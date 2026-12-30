// Directly authored from the paired Oracle and pinned XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[
        TriggeredAbility::attacks(&[
            Instruction::may(1),
            Instruction::mill(PlayerSet::Controller, 2),
        ]),
        TriggeredAbility::untargeted(
            TriggerCondition::LandCardsEnterYourGraveyardFromLibrary,
            &[Instruction::ReturnGraveyardArrivalBatch { tapped: true }],
        ),
    ],
    activated: &[ActivatedAbility::crew::<1>()],
    extras: &CardExtras {
        vehicle_stats: Some(Stats {
            power: 5,
            toughness: 5,
        }),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
