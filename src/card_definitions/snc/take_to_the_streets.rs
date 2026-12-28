pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::grow_creatures(CreatureSet::YOURS, 2, 2),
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
