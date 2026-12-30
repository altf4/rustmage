pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::mill(PlayerSet::Opponent, 3),
            Instruction::CastOpponentGraveyardFreeThenExile,
        ],
    ),
    extras: &CardExtras {
        split_parent: Some(Card::from_catalogue_id(1566)),
        cost_alternatives: &[
            ManaCost::with_symbols(4, &[ChoiceColor::Blue, ChoiceColor::Black]),
            ManaCost::with_symbols(4, &[ChoiceColor::Black; 2]),
        ],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
