pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(TargetPlan::NONE, &[Instruction::DiscardUpToOneDraw]),
    extras: &CardExtras {
        adventure_parent: Some(Card(10493)),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
