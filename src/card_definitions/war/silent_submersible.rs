pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SourceCombatDamagePlayerOrPlaneswalker,
        &[Instruction::draw(1)],
    )],
    activated: &[ActivatedAbility::crew::<2>()],
    extras: &CardExtras {
        vehicle_stats: Some(Stats {
            power: 2,
            toughness: 3,
        }),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
