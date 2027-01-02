pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::PLAYER),
        &[Instruction::mill(PlayerSet::Targeted, 8)],
    ),
    extras: &CardExtras {
        split_parent: Some(Card::from_catalogue_id(19978)),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
