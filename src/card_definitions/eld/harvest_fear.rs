pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Player {
            opponent_only: true,
        }),
        &[Instruction::Discard(PlayerSet::Targeted, 2)],
    ),
    extras: &CardExtras {
        adventure_parent: Some(Card(10461)),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
