pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    triggers: &[TriggeredAbility::enters(&[Instruction::grow_group(
        BattlefieldGroup::YOUR_OTHER_CREATURES,
        1,
        1,
    )])],
    extras: &CardExtras {
        suspend: Some(SuspendCost {
            time: 5,
            cost: ManaCost::with_symbols(0, &[ChoiceColor::White]),
        }),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
