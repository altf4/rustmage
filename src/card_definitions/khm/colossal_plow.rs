pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility::attacks(&[
        Instruction::add_turn_mana(ManaUnit::Colored(ChoiceColor::White), AmountValue::Fixed(3)),
        Instruction::gain_life(3),
    ])],
    activated: &[ActivatedAbility::crew::<6>()],
    extras: &CardExtras {
        vehicle_stats: Some(Stats {
            power: 6,
            toughness: 3,
        }),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
