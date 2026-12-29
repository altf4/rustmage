pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::ARTIFACT_OR_CREATURE),
        &[
            Instruction::EXILE,
            Instruction::CreateTokens {
                players: PlayerSet::TargetController,
                token: Card::from_catalogue_id(5616),
                amount: AmountValue::Fixed(1),
                tapped: false,
            },
        ],
    ),
    extras: &CardExtras {
        foretell_cost: Some(ManaCost::with_symbols(0, &[ChoiceColor::Blue])),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
