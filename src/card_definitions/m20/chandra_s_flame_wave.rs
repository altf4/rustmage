pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Player {
            opponent_only: false,
        }),
        &[
            Instruction::DamagePlayersAndPermanents {
                players: PlayerSet::Targeted,
                permanent_controllers: PlayerSet::Targeted,
                kinds: 1,
                amount: AmountValue::Fixed(2),
            },
            Instruction::SearchRequiredLibraryAndOrGraveyardToHand(SearchFilter::Name(
                "Chandra, Flame's Fury",
            )),
        ],
    ),
    ..CardRules::EMPTY
};
