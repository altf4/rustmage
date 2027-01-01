pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(0, 5),
    keywords: Keywords::DEFENDER.union(Keywords::FLYING),
    extras: &CardExtras {
        morph: Some(MorphSpec {
            mana: ManaCost::BLUE,
            megamorph: false,
        }),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
