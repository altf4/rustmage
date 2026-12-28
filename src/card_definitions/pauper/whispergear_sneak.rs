pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    extras: &CardExtras {
        draft: Some(DraftAbility::InspectPack),
        has_rules_abilities: Some(true),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
