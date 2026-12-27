pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Creature),
        &[
            Instruction::PutCounters {
                subject: Subject::Targets,
                kind: CounterKind::PlusOne,
                amount: 1,
            },
            Instruction::AffectBattlefieldGroup {
                filters: &[BattlefieldFilter {
                    kinds: 1,
                    relation: 0,
                    nonland: false,
                    tapped: None,
                    without: Keywords::NONE,
                    subtype: None,
                    max_mana: u32::MAX,
                }],
                predicate: &TargetPredicate::HasCounter(CounterKind::PlusOne),
                effect: BattlefieldGroupEffect::AddCounter(CounterKind::PlusOne),
            },
        ],
    ),
    ..CardRules::EMPTY
};
