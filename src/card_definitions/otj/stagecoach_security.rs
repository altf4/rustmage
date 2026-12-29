pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 5),
    triggers: &[TriggeredAbility::enters(&[Instruction::affect_group(
        BattlefieldGroup::YOUR_CREATURES,
        BattlefieldGroupEffect::Modify {
            power: 1,
            toughness: 1,
            amount: AmountValue::Fixed(1),
            keywords: Keywords::VIGILANCE,
        },
    )])],
    extras: &CardExtras {
        plot_cost: Some(ManaCost::with_symbols(3, &[ChoiceColor::White])),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
