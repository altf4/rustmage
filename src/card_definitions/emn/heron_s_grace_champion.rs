pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    keywords: Keywords::FLASH.union(Keywords::LIFELINK),
    triggers: &[TriggeredAbility::enters(&[Instruction::affect_group(
        BattlefieldGroup::Creatures(&[CreatureFilter::OTHER_YOURS.with_subtype("Human")]),
        BattlefieldGroupEffect::Modify {
            power: 1,
            toughness: 1,
            amount: AmountValue::Fixed(1),
            keywords: Keywords::LIFELINK,
        },
    )])],
    ..CardRules::EMPTY
};
