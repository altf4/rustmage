pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::mill(PlayerSet::Controller, 6),
            Instruction::SelectMilled(MilledSelectionSpec {
                filter: MilledFilter::Kinds(INSTANT_OR_SORCERY),
                count: MilledCount::All,
                destination: MilledDestination::Hand,
            }),
        ],
    ),
    extras: &CardExtras {
        adventure_parent: Some(Card(1764)),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
