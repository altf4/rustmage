pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(object(16)),
        &[
            Instruction::IfTargetManaValueAtMost {
                maximum: 1,
                skip: 3,
            },
            Instruction::Destroy,
            Instruction::draw(1),
            Instruction::Skip(1),
            Instruction::Destroy,
        ],
    ),
    extras: &CardExtras {
        uncounterable: true,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
