pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::PLAYER),
        &[
            Instruction::IfKicked { skip: 2 },
            Instruction::discard_from(PlayerSet::Targeted, AmountValue::Fixed(3)),
            Instruction::Skip(1),
            Instruction::discard_from(PlayerSet::Targeted, AmountValue::Fixed(1)),
        ],
    ),
    extras: &CardExtras {
        kicker_cost: Some(generic(4)),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
