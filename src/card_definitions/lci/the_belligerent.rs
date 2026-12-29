pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility::attacks(&[
        Instruction::create_tokens(Card(5302), 1),
        Instruction::GrantLibraryTopPlayUntilEndTurn,
    ])],
    activated: &[ActivatedAbility::crew::<3>()],
    extras: &CardExtras {
        vehicle_stats: Some(Stats {
            power: 5,
            toughness: 5,
        }),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
