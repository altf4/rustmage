pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(TargetPlan::NONE, &[Instruction::scry(2)]),
    extras: &CardExtras {
        adventure_parent: Some(Card(407)),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
