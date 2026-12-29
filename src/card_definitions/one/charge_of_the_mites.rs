pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode {
            text: "Deal damage to a creature or planeswalker",
            targets: one(TargetRule::CREATURE_OR_PLANESWALKER),
            program: &[Instruction::Damage(AmountValue::Stat(StatValue::Count(
                CountFilter::controlled(CREATURE_KIND),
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
