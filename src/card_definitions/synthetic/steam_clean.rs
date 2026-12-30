pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::NONLAND_PERMANENT),
        &[Instruction::RETURN_TO_HAND],
    ),
    extras: &CardExtras {
        adventure_parent: Some(Card(3707)),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
