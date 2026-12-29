pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::up_to(2, TargetRule::CREATURE),
        &[Instruction::Tap],
    ),
    extras: &CardExtras {
        adventure_parent: Some(Card::from_catalogue_id(10358)),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
