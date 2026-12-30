pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::graveyard(0, TargetRelation::Any)),
        &[Instruction::EXILE],
    ),
    extras: &CardExtras {
        flashback_cost: Some(ManaCost::BLACK),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
