pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 5),
    triggers: &[TriggeredAbility::attacks(&[Instruction::grow_group(
        BattlefieldGroup::YOUR_CREATURES,
        1,
        0,
    )])],
    extras: &CardExtras {
        cost_alternatives: &[ManaCost::with_symbols(3, &[ChoiceColor::White])],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
