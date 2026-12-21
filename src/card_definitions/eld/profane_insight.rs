pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::Draw(PlayerSet::Controller, 1),
            Instruction::LoseLife(PlayerSet::Controller, 1),
        ],
    ),
    extras: &CardExtras {
        adventure_parent: Some(Card(10446)),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
