pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Object(ObjectTarget {
            kinds: CREATURE_KIND,
            max_mana: 3,
            ..ObjectTarget::OPPONENTS
        })),
        &[Instruction::RETURN_TO_HAND],
    ),
    extras: &CardExtras {
        adventure_parent: Some(Card(383)),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
