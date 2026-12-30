pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::IfKicked { skip: 2 },
            Instruction::create_tokens(Card(6979), 4),
            Instruction::Skip(1),
            Instruction::create_tokens(Card(6979), 2),
        ],
    ),
    extras: &CardExtras {
        kicker_cost: Some(generic(4)),

        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
