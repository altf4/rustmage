pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    extras: &CardExtras {
        morph: Some(MorphSpec {
            mana: generic(5),
            megamorph: false,
        }),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
