pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::CREATURE),
        &[
            Instruction::IfBargained { skip: 2 },
            Instruction::grow(Subject::Targets, -5, -5),
            Instruction::Skip(1),
            Instruction::grow(Subject::Targets, -3, -3),
        ],
    ),
    extras: &CardExtras {
        bargain_reduction: Some(0),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
