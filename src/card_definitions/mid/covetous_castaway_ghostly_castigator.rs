pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 3),
    extras: &CardExtras {
        transforming_double_face: true,
        disturb_cost: Some(ManaCost::with_symbols(3, &[ChoiceColor::Blue; 2])),
        ..CardExtras::EMPTY
    },
    triggers: &[TriggeredAbility::dies(&[Instruction::mill(
        PlayerSet::Controller,
        3,
    )])],
    ..CardRules::EMPTY
};
