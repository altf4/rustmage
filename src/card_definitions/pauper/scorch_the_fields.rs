pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::LAND),
        &[
            Instruction::DESTROY,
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
