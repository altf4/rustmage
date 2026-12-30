pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::SPELL),
        &[
            Instruction::Counter,
            Instruction::IfAmountAtLeast {
                value: AmountValue::Stat(StatValue::HasColor {
                    filter: CountFilter::controlled(CREATURE_KIND),
                    color: ChoiceColor::Blue,
                }),
                minimum: 1,
                skip: 2,
            },
            Instruction::draw(1),
            Instruction::discard(1),
        ],
    ),
    ..CardRules::EMPTY
};
