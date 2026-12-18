pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::GrowCreaturesScaled {
            filter: CreatureFilter {
                relation: 0,
                other: false,
                subtype: None,
                keyword: Keywords::NONE,
                attacking: false,
                tokens: None,
                artifact: false,
            },
            excluding_subtype: None,
            amount: AmountValue::Devotion(ChoiceColor::Green),
            power: 1,
            toughness: 1,
        }],
    ),
    ..CardRules::EMPTY
};
