pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 2),
    triggers: &[TriggeredAbility::attacks(&[Instruction::LoseLife(
        PlayerSet::OpponentsWithoutControlledPermanents(&[ControlledPermanentFilter {
            all_kinds: CREATURE_KIND,
            subtype: Some("Elf"),
            ..ControlledPermanentFilter::ANY
        }]),
        AmountValue::Fixed(1),
    )])],
    ..CardRules::EMPTY
};
