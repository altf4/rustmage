pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::Mill(
            PlayerSet::Controller,
            MillAmount::Fixed(4),
        )],
    ),
    extras: &CardExtras {
        adventure_parent: Some(Card(16543)),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
