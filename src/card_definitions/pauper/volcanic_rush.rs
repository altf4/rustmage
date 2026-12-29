pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::affect_group(
            BattlefieldGroup::Creatures(&[CreatureFilter {
                attacking: true,
                ..CreatureFilter::ANY
            }]),
            BattlefieldGroupEffect::Modify {
                power: 2,
                toughness: 0,
                amount: AmountValue::Fixed(1),
                keywords: Keywords::TRAMPLE,
            },
        )],
    ),
    ..CardRules::EMPTY
};
