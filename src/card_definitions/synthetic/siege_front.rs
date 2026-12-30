pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    extras: &CardExtras {
        battle_defense: 5,
        ..CardExtras::TRANSFORMING
    },
    ..CardRules::EMPTY
};
