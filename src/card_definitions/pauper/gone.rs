pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::OPPOSING_CREATURE),
        &[Instruction::RETURN_TO_HAND],
    ),
    extras: &CardExtras {
        split_parent: Some(Card(16530)),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
