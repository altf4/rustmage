pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 6),
    keywords: Keywords::HASTE.union(Keywords::MENACE),
    triggers: &[TriggeredAbility::enters(&[Instruction::affect_group(
        BattlefieldGroup::YOUR_OTHER_CREATURES,
        BattlefieldGroupEffect::Modify {
            power: 1,
            toughness: 0,
            amount: AmountValue::Fixed(1),
            keywords: Keywords::MENACE,
        },
    )])],
    extras: &CardExtras {
        meld_face: true,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
