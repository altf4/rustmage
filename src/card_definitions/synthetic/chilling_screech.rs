pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::SpellCharacteristics {
            colors: 0,
            min_mana: 0,
            max_mana: 2,
        }),
        &[Instruction::Counter],
    ),
    extras: &CardExtras {
        omen_parent: Some(Card(3624)),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
