pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::creature_you_control()),
        &[
            Instruction::PutCounters {
                subject: Subject::Targets,
                kind: CounterKind::PlusOne,
                amount: 2,
            },
            Instruction::GrowOtherThanTargetedControlledCreatures {
                power: 1,
                toughness: 1,
            },
        ],
    ),
    ..CardRules::EMPTY
};
