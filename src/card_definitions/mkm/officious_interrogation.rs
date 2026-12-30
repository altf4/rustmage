pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::up_to(2, TargetRule::PLAYER),
        &[Instruction::Investigate {
            players: PlayerSet::Controller,
            clue: Card::from_catalogue_id(5296),
            amount: AmountValue::TargetPlayersCreatureCount,
        }],
    ),
    extras: &CardExtras {
        additional_target_mana: Some(ManaCost::with_symbols(
            0,
            &[ChoiceColor::White, ChoiceColor::Blue],
        )),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
