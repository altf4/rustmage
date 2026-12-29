const TREASURE: Card = Card::from_catalogue_id(5302);

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility::attacks(&[Instruction::CreateTokens {
        players: PlayerSet::Controller,
        token: TREASURE,
        amount: AmountValue::CrewContributorCount,
        tapped: false,
    }])],
    activated: &[ActivatedAbility {
        once_per_turn: true,
        ..ActivatedAbility::untargeted(ActivationCost::ZERO, &[Instruction::Crew { minimum: 1 }])
    }],
    extras: &CardExtras {
        vehicle_stats: Some(Stats {
            power: 6,
            toughness: 5,
        }),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
