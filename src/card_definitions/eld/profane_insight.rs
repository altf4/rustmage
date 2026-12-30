pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::draw(1), Instruction::lose_life(1)],
    ),
    extras: &CardExtras {
        adventure_parent: Some(Card(10446)),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
