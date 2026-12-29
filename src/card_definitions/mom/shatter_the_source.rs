// Directly authored from the pinned Oracle and XMage implementation.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode {
            text: "Deal six damage to a creature, planeswalker, or battle",
            targets: one(object(1 | PLANESWALKER_KIND | BATTLE_KIND)),
            program: &[Instruction::damage(6)],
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
