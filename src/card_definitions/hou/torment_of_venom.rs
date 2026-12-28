pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Creature),
        &[
            Instruction::PutCounters {
                subject: Subject::Targets,
                kind: CounterKind::MinusOne,
                amount: 3,
            },
            Instruction::SacrificeDiscardOrLoseLifeFor {
                player: PlayerSet::TargetController,
                life: 3,
                exclude_target: true,
            },
        ],
    ),
    ..CardRules::EMPTY
};
