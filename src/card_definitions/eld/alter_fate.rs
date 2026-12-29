pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::in_your_graveyard(1)),
        &[Instruction::RETURN_TO_HAND],
    ),
    extras: &CardExtras {
        adventure_parent: Some(Card(10457)),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
