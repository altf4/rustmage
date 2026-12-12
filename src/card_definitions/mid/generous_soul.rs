pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    keywords: Keywords::FLYING.union(Keywords::VIGILANCE),
    extras: &CardExtras {
        zone_replacement: Some(ZoneReplacementRule::ExileSelfInsteadOfGraveyard),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
