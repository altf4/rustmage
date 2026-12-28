pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::GrowCreaturesScaled {
                filter: CreatureFilter::OPPONENTS,
                excluding_subtype: None,
                amount: AmountValue::ColorsSpent,
                power: -1,
                toughness: 0,
            },
            Instruction::draw(1),
        ],
    ),
    ..CardRules::EMPTY
};
