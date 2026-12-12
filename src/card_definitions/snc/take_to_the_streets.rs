pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::BoostControlledPermanents {
                filter: ControlledPermanentFilter {
                    all_kinds: 1,
                    ..ControlledPermanentFilter::ANY
                },
                stats: Stats {
                    power: 2,
                    toughness: 2,
                },
                keywords: Keywords::NONE,
            },
            Instruction::BoostControlledPermanents {
                filter: ControlledPermanentFilter {
                    subtype: Some("Citizen"),
                    ..ControlledPermanentFilter::ANY
                },
                stats: Stats {
                    power: 1,
                    toughness: 1,
                },
                keywords: Keywords::VIGILANCE,
            },
        ],
    ),
    ..CardRules::EMPTY
};
