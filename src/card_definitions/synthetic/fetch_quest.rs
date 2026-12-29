pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::mill(PlayerSet::Controller, 7),
            Instruction::SelectMilled(MilledSelectionSpec {
                filter: MilledFilter::Kinds(CREATURE_KIND | LAND_KIND | ENCHANTMENT_KIND),
                count: MilledCount::Range {
                    minimum: 1,
                    maximum: 1,
                },
                destination: MilledDestination::Battlefield,
            }),
        ],
    ),
    extras: &CardExtras {
        adventure_parent: Some(Card(522)),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
