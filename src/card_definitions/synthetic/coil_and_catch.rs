pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::draw(3), Instruction::discard(1)],
    ),
    extras: &CardExtras {
        omen_parent: Some(Card(2654)),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
