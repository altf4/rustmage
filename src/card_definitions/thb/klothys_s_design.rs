pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::GrowCreaturesScaled {
            filter: CreatureFilter::YOURS,
            excluding_subtype: None,
            amount: AmountValue::Devotion(ChoiceColor::Green),
            power: 1,
            toughness: 1,
        }],
    ),
    ..CardRules::EMPTY
};
