pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Creature),
        &[
            Instruction::put_counters(Subject::Targets, CounterKind::MinusOne, 3),
            Instruction::SacrificeDiscardOrLoseLifeFor {
                player: PlayerSet::TargetController,
                life: 3,
                exclude_target: true,
            },
        ],
    ),
    ..CardRules::EMPTY
};
