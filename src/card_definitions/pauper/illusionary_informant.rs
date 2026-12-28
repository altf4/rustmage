pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 3),
    keywords: Keywords::FLYING,
    extras: &CardExtras {
        draft: Some(DraftAbility::WatchNextPlayerPick),
        has_rules_abilities: Some(true),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
