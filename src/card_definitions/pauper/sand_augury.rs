pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::scry(1), Instruction::draw(1)],
    ),
    extras: &CardExtras {
        adventure_parent: Some(Card(16560)),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
