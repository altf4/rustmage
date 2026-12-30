pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::CREATURE),
        &[
            Instruction::IfKicked { skip: 2 },
            Instruction::copy_tokens(Subject::Targets, 5),
            Instruction::Skip(1),
            Instruction::copy_tokens(Subject::Targets, 1),
        ],
    ),
    extras: &CardExtras {
        kicker_cost: Some(generic(5)),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
