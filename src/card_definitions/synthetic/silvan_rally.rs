pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::mill(PlayerSet::Controller, 4),
            Instruction::SelectMilled(MilledSelectionSpec {
                filter: MilledFilter::Kinds(LAND_KIND),
                count: MilledCount::Range {
                    minimum: 0,
                    maximum: 2,
                },
                destination: MilledDestination::Hand,
            }),
        ],
    ),
    extras: &CardExtras {
        adventure_parent: Some(Card(4559)),
        cost_alternatives: &[
            ManaCost::with_symbols(1, &[ChoiceColor::Blue, ChoiceColor::Green]),
            ManaCost::with_symbols(1, &[ChoiceColor::Blue; 2]),
        ],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
