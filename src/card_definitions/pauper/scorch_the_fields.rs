pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(object(2)),
        &[
            Instruction::Destroy,
            Instruction::damage_group(
                BattlefieldGroup::Matching(&[BattlefieldFilter {
                    subtype: Some("Human"),
                    ..BattlefieldFilter::CREATURE
                }]),
                AmountValue::Fixed(1),
            ),
        ],
    ),
    ..CardRules::EMPTY
};
