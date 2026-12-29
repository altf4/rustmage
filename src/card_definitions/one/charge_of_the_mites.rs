pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode {
            text: "Deal damage to a creature or planeswalker",
            targets: one(object(1 | PLANESWALKER_KIND)),
            program: &[Instruction::Damage(AmountValue::Stat(StatValue::Count(
                CountFilter::controlled(1),
            )))],
        },
        SpellMode {
            text: "Create two Phyrexian Mites",
            targets: TargetPlan::NONE,
            program: &[Instruction::create_tokens(Card(6677), 2)],
        },
    ]),
    ..CardRules::EMPTY
};
