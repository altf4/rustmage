pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    keywords: Keywords::FLYING,
    triggers: &[TriggeredAbility::enters(&[Instruction::affect_group(
        BattlefieldGroup::YOUR_CREATURES,
        BattlefieldGroupEffect::Modify {
            power: 1,
            toughness: 0,
            amount: AmountValue::Fixed(1),
            keywords: Keywords::FIRST_STRIKE,
        },
    )])],
    activated: &[ActivatedAbility::cycling_with(
        generic(1),
        &[Instruction::search(SearchSpec::reveal_to_hand(
            SearchFilter::Subtype("Plains"),
            1,
        ))],
    )],
    ..CardRules::EMPTY
};
