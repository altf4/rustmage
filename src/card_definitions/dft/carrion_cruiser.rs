// Complete Oracle/XMage: after milling, choose from the entire current own graveyard.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility::enters(&[
        Instruction::mill(PlayerSet::Controller, 2),
        Instruction::CollectGraveyard,
        Instruction::SelectMilled(MilledSelectionSpec {
            filter: MilledFilter::KindsOrSubtype {
                kinds: CREATURE_KIND,
                subtype: "Vehicle",
            },
            count: MilledCount::Range {
                minimum: 1,
                maximum: 1,
            },
            destination: MilledDestination::Hand,
        }),
    ])],
    activated: &[ActivatedAbility::crew::<1>()],
    extras: &CardExtras {
        vehicle_stats: Some(Stats {
            power: 3,
            toughness: 2,
        }),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
