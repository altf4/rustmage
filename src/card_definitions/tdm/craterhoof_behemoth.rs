pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 5),
    keywords: Keywords::HASTE,
    triggers: &[TriggeredAbility::enters(&[Instruction::affect_group(
        BattlefieldGroup::YOUR_CREATURES,
        BattlefieldGroupEffect::Modify {
            power: 1,
            toughness: 1,
            amount: AmountValue::Stat(StatValue::Count(CountFilter::controlled(CREATURE_KIND))),
            keywords: Keywords::TRAMPLE,
        },
    )])],
    ..CardRules::EMPTY
};
