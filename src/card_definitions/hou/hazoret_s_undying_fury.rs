pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::ShuffleYourLibrary,
            Instruction::ExileTopLibrary {
                players: PlayerSet::Controller,
                amount: AmountValue::Fixed(4),
                result: LibraryExile::Remember,
            },
            Instruction::CastRememberedExileFreeUpTo(StatValue::Fixed(5)),
            Instruction::PreventKindsUntapInPlayersNextStep {
                players: PlayerSet::Controller,
                kinds: LAND_KIND,
            },
        ],
    ),
    ..CardRules::EMPTY
};
