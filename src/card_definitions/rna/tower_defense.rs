pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::BoostControlledPermanents {
            filter: ControlledPermanentFilter {
                all_kinds: 1,
                ..ControlledPermanentFilter::ANY
            },
            stats: Stats {
                power: 0,
                toughness: 5,
            },
            keywords: Keywords::REACH,
        }],
    ),
    ..CardRules::EMPTY
};
