pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::OPPONENT),
        &[
            Instruction::DiscardRememberCount {
                players: PlayerSet::Targeted,
                amount: 2,
            },
            Instruction::Draw(PlayerSet::Controller, AmountValue::MovedCountShortfall(2)),
        ],
    ),
    extras: &CardExtras {
        foretell_cost: Some(ManaCost::with_symbols(1, &[ChoiceColor::Black])),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
