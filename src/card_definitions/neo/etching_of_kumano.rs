pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    keywords: Keywords::HASTE,
    extras: &CardExtras {
        zone_replacement: Some(ZoneReplacementRule::ExileCreatureDamagedByController),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
