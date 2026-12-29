// Directly authored from the complete pinned Oracle and XMage implementation.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::mill(PlayerSet::Controller, 7),
            Instruction::SelectMilled(MilledSelectionSpec {
                filter: MilledFilter::Kinds(CREATURE_KIND),
                count: MilledCount::Range {
                    minimum: 1,
                    maximum: 1,
                },
                destination: MilledDestination::Battlefield,
            }),
        ],
    ),
    extras: &CardExtras {
        prepared_identity: Some("@prepare/vastlands_scavenger_bind_to_life"),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
