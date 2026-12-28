pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::GrowCreaturesScaled {
            filter: CreatureFilter::ANY,
            excluding_subtype: Some("Elf"),
            amount: AmountValue::Fixed(2),
            power: -1,
            toughness: -1,
        }],
    ),
    ..CardRules::EMPTY
};
