pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::IfAmountAtLeast {
                value: AmountValue::Stat(StatValue::GRAVEYARD_CARDS),
                minimum: 7,
                skip: 2,
            },
            Instruction::search(SearchSpec::to_battlefield(SearchFilter::BasicLand, 3, true)),
            Instruction::Skip(1),
            Instruction::search(SearchSpec::to_battlefield(SearchFilter::BasicLand, 1, true)),
        ],
    ),
    ..CardRules::EMPTY
};
