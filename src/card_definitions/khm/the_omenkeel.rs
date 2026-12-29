pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    extras: &CardExtras {
        vehicle_stats: Some(Stats {
            power: 3,
            toughness: 3,
        }),
        ..CardExtras::EMPTY
    },
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::PlayerDamaged {
            subject: DamageSubject::ControlledSubtypes(&["Vehicle"]),
            combat_only: true,
            opponent_only: false,
            one_or_more: false,
        },
        &[
            Instruction::ExileTopLibraryRemember {
                players: PlayerSet::DamagedPlayer,
                amount: AmountValue::DamageEventAmount,
            },
            Instruction::GrantExiledResultLandPlayWhileExiled,
        ],
    )],
    activated: &[ActivatedAbility::crew::<1>()],
    ..CardRules::EMPTY
};
