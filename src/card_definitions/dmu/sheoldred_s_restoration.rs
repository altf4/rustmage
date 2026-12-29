pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::in_your_graveyard(CREATURE_KIND)),
        &[
            Instruction::RememberCount(AmountValue::TargetCardManaValue(0)),
            Instruction::return_targets(ReturnSpec::OWNER),
            Instruction::IfKicked { skip: 2 },
            Instruction::GainLife(PlayerSet::Controller, AmountValue::MovedCount),
            Instruction::Skip(1),
            Instruction::LoseLife(PlayerSet::Controller, AmountValue::MovedCount),
            Instruction::ExileResolvingSpell,
        ],
    ),
    extras: &CardExtras {
        kicker_cost: Some(ManaCost::with_symbols(2, &[ChoiceColor::White])),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
