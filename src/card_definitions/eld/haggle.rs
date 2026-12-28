pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(TargetPlan::NONE, &[Instruction::discard_up_to_draw(1)]),
    extras: &CardExtras {
        adventure_parent: Some(Card(10493)),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
