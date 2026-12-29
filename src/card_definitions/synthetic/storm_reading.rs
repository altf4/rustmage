pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::draw(4), Instruction::discard(2)],
    ),
    extras: &CardExtras {
        adventure_parent: Some(Card(1673)),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
