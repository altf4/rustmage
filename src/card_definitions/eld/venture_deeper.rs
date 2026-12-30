pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::PLAYER),
        &[Instruction::mill(PlayerSet::Targeted, 4)],
    ),
    extras: &CardExtras {
        adventure_parent: Some(Card::from_catalogue_id(10411)),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
