pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(6, 6),
    triggers: &[
        TriggeredAbility::enters(&[Instruction::create_tokens(Card(5238), 1)]),
        TriggeredAbility::untargeted(
            TriggerCondition::LANDFALL,
            &[Instruction::affect_group(
                BattlefieldGroup::YOUR_CREATURES,
                BattlefieldGroupEffect::Modify {
                    power: 1,
                    toughness: 1,
                    amount: AmountValue::Fixed(1),
                    keywords: Keywords::HASTE.union(Keywords::VIGILANCE),
                },
            )],
        ),
    ],
    keywords: Keywords::TRAMPLE,
    ..CardRules::EMPTY
};
