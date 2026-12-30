pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Union(&[
            TargetRule::OPPONENT,
            TargetRule::PLANESWALKER,
        ])),
        &[
            Instruction::damage_amount(AmountValue::Stat(StatValue::Count(CountFilter {
                subtype: Some("Vampire"),
                ..CountFilter::controlled(0)
            }))),
            Instruction::draw(1),
        ],
    ),
    ..CardRules::EMPTY
};
