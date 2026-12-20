pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::SpellCharacteristics {
            colors: 0,
            min_mana: 0,
            max_mana: 3,
        }),
        &[Instruction::Counter],
    ),
    extras: &CardExtras {
        adventure_parent: Some(Card::from_catalogue_id(10406)),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
