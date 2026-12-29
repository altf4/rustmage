pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::in_your_graveyard(CREATURE_KIND)),
        &[
            Instruction::RememberCount(AmountValue::TargetCardManaValue(0)),
            Instruction::return_targets(ReturnSpec::OWNER),
            Instruction::IfKicked { skip: 2 },
            Instruction::GainLife(PlayerSet::Controller, AmountValue::RememberedCount),
            Instruction::Skip(1),
            Instruction::LoseLife(PlayerSet::Controller, AmountValue::RememberedCount),
            Instruction::ExileResolvingSpell,
        ],
    ),
    extras: &CardExtras {
        kicker_cost: Some(ManaCost {
            colored: [1, 0, 0, 0, 0, 0],
            generic: 2,
        }),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
