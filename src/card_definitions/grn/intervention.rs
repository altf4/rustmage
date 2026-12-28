pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Any),
        &[Instruction::damage(3), Instruction::gain_life(3)],
    ),
    extras: &CardExtras {
        split_parent: Some(Card::from_catalogue_id(11465)),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
