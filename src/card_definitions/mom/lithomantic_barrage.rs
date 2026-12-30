// Directly authored from the pinned Oracle and XMage implementation.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::CREATURE_OR_PLANESWALKER),
        &[
            Instruction::IfLiveTarget {
                predicate: LiveTargetPredicate::Colors(colors::WHITE | colors::BLUE),
                skip: 2,
            },
            Instruction::damage(5),
            Instruction::Skip(1),
            Instruction::damage(1),
        ],
    ),
    extras: &CardExtras {
        uncounterable: true,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
