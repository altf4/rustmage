pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::mill(PlayerSet::Controller, 4),
            Instruction::SelectMilled(MilledSelectionSpec {
                filter: MilledFilter::KindsOrSubtype {
                    kinds: INSTANT_OR_SORCERY,
                    subtype: "Faerie",
                },
                count: MilledCount::Range {
                    minimum: 1,
                    maximum: 1,
                },
                destination: MilledDestination::Hand,
            }),
        ],
    ),
    extras: &CardExtras {
        adventure_parent: Some(Card(3155)),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
