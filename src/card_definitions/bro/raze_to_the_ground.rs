pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::ARTIFACT),
        &[
            Instruction::IfTargetManaValueAtMost {
                maximum: AmountValue::Fixed(1),
                skip: 3,
            },
            Instruction::DESTROY,
            Instruction::draw(1),
            Instruction::Skip(1),
            Instruction::DESTROY,
        ],
    ),
    extras: &CardExtras {
        uncounterable: true,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
