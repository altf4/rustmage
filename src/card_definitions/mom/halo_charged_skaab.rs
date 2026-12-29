pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    triggers: &[TriggeredAbility::enters(&[
        Instruction::mill(PlayerSet::Each, 2),
        Instruction::CollectGraveyard,
        Instruction::SelectMilled(MilledSelectionSpec {
            filter: MilledFilter::Kinds(BATTLE_KIND | INSTANT_OR_SORCERY),
            count: MilledCount::Range {
                minimum: 0,
                maximum: 1,
            },
            destination: MilledDestination::LibraryTop,
        }),
    ])],
    ..CardRules::EMPTY
};
