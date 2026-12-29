// Direct typed behavior from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode {
            text: "Destroy a creature with mana value 3 or less",
            targets: one(TargetRule::ManaValueAtMost {
                base: &TargetRule::CREATURE,
                amount: AmountValue::Fixed(3),
                maximum: Some(3),
            }),
            program: &[Instruction::DESTROY],
        },
        SpellMode {
            text: "Return a creature to its owner's hand",
            targets: one(TargetRule::CREATURE),
            program: &[Instruction::RETURN_TO_HAND],
        },
    ]),
    ..CardRules::EMPTY
};
