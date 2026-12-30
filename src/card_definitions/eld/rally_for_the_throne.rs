pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::create_tokens(Card::from_catalogue_id(5254), 2),
            Instruction::IfAmountAtLeast {
                value: AmountValue::ManaSpentOfColor(ChoiceColor::White),
                minimum: 3,
                skip: 1,
            },
            Instruction::GainLife(
                PlayerSet::Controller,
                AmountValue::Stat(StatValue::Count(CountFilter::controlled(CREATURE_KIND))),
            ),
        ],
    ),
    ..CardRules::EMPTY
};
