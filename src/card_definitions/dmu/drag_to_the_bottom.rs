pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::GrowCreaturesScaled {
            filter: CreatureFilter {
                relation: -1,
                other: false,
                subtype: None,
                keyword: Keywords::NONE,
                attacking: false,
                tokens: None,
                artifact: false,
            },
            excluding_subtype: None,
            amount: AmountValue::Sum(&[
                AmountValue::Fixed(1),
                AmountValue::Stat(StatValue::ControllerDomain),
            ]),
            power: -1,
            toughness: -1,
        }],
    ),
    ..CardRules::EMPTY
};
