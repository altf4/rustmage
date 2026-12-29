pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    triggers: &[TriggeredAbility::enters(&[
        Instruction::MayRevealHandSubtype {
            subtype: "Dinosaur",
            skip: 2,
        },
        Instruction::gain_life(3),
        Instruction::Skip(2),
        Instruction::IfAmountAtLeast {
            value: AmountValue::Stat(StatValue::Count(CountFilter {
                subtype: Some("Dinosaur"),
                other: true,
                ..CountFilter::controlled(0)
            })),
            minimum: 1,
            skip: 1,
        },
        Instruction::gain_life(3),
    ])],
    ..CardRules::EMPTY
};
