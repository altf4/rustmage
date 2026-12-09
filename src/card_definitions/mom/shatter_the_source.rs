// Directly authored from the pinned Oracle and XMage implementation.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode {
            text: "Deal six damage to a creature, planeswalker, or battle",
            targets: one(TargetRule::Union(&[
                object(1 | 64),
                TargetRule::Filtered {
                    base: &object(0),
                    predicate: &TargetPredicate::Kinds(256),
                },
            ])),
            program: &[Instruction::Damage(6)],
        },
        SpellMode {
            text: "Destroy an artifact",
            targets: one(object(16)),
            program: &[Instruction::Destroy],
        },
    ]),
    extras: &CardExtras {
        has_convoke: true,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
