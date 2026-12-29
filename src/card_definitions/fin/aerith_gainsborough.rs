pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    keywords: Keywords::LIFELINK,
    triggers: &[
        TriggeredAbility::untargeted(
            TriggerCondition::LifeGained {
                first_only: false,
                own_turn: false,
            },
            &[Instruction::put_counters(
                Subject::Source,
                CounterKind::PlusOne,
                1,
            )],
        ),
        TriggeredAbility::dies(&[Instruction::AffectBattlefieldGroup {
            group: BattlefieldGroup::YOUR_CREATURES,
            predicates: &[TargetPredicate::Legendary],
            effect: BattlefieldGroupEffect::AddCounters {
                kind: CounterKind::PlusOne,
                amount: AmountValue::SourceCounterQuantity(CounterKind::PlusOne),
                remember: false,
            },
        }]),
    ],
    ..CardRules::EMPTY
};
