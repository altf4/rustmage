// Direct typed behavior from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode {
            text: "Destroy a creature with mana value 3 or less",
            targets: one(TargetRule::ManaValueAtMost {
                base: &TargetRule::Creature,
                amount: AmountValue::Fixed(3),
                maximum: Some(3),
            }),
            program: &[Instruction::Destroy],
        },
        SpellMode {
            text: "Return a creature to its owner's hand",
            targets: one(TargetRule::Creature),
            program: &[Instruction::ReturnToHand],
        },
    ]),
    ..CardRules::EMPTY
};
