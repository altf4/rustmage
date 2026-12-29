pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    triggers: &[TriggeredAbility::enters(&[Instruction::affect_group(
        BattlefieldGroup::YOUR_CREATURES,
        BattlefieldGroupEffect::Modify {
            power: 1,
            toughness: 0,
            amount: AmountValue::Fixed(1),
            keywords: Keywords::HASTE,
        },
    )])],
    extras: &CardExtras {
        foretell_cost: Some(ManaCost::with_symbols(4, &[ChoiceColor::Red])),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
