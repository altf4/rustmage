pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 1),
    keywords: Keywords::FLYING,
    extras: &CardExtras {
        draft: Some(DraftAbility::RevealAndWatchPack),
        has_rules_abilities: Some(true),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
