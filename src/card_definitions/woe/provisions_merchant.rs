pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    triggers: &[
        TriggeredAbility::enters(&[Instruction::create_tokens(Card(5246), 1)]),
        TriggeredAbility::attacks(&[
            Instruction::may_sacrifice(SacrificeFilter::FOOD, 1),
            Instruction::affect_group(
                BattlefieldGroup::ATTACKERS,
                BattlefieldGroupEffect::Modify {
                    power: 1,
                    toughness: 1,
                    amount: AmountValue::Fixed(1),
                    keywords: Keywords::TRAMPLE,
                },
            ),
        ]),
    ],
    ..CardRules::EMPTY
};
