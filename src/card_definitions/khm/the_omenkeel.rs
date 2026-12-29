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
        &[Instruction::ExileTopLibrary {
            players: PlayerSet::DamagedPlayer,
            amount: AmountValue::DamageEventAmount,
            result: LibraryExile::Grant(ExileGrant {
                access: ExileAccess::Lands,
                ..ExileGrant::play(ExileWindow::WhileExiled)
            }),
        }],
    )],
    activated: &[ActivatedAbility::crew::<1>()],
    ..CardRules::EMPTY
};
