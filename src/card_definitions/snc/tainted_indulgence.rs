const DISTINCT: StatValue = StatValue::DistinctManaValues(CountFilter::in_your_graveyard(0));
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::draw(2),
            Instruction::IfAmountAtLeast {
                value: AmountValue::Stat(DISTINCT),
                minimum: 5,
                skip: 1,
            },
            Instruction::Skip(1),
            Instruction::discard(1),
        ],
    ),
    ..CardRules::EMPTY
};
