pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::affect_group(
            BattlefieldGroup::Creatures(&[CreatureFilter {
                subtype: Some("Vampire"),
                ..CreatureFilter::YOURS
            }]),
            BattlefieldGroupEffect::Modify {
                power: 2,
                toughness: 0,
                amount: AmountValue::Fixed(1),
                keywords: Keywords::FIRST_STRIKE,
            },
        )],
    ),
    ..CardRules::EMPTY
};
