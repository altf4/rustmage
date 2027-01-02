pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 2),
    triggers: &[
        TriggeredAbility::EVOLVE,
        TriggeredAbility::untargeted(
            TriggerCondition::SelfEvolves,
            &[Instruction::AffectBattlefieldGroup {
                group: BattlefieldGroup::YOUR_OTHER_CREATURES,
                predicates: &[TargetPredicate::HasCounter(CounterKind::PlusOne)],
                effect: BattlefieldGroupEffect::AddCounters {
                    kind: CounterKind::PlusOne,
                    amount: AmountValue::Fixed(1),
                    remember: false,
                },
            }],
        ),
    ],
    ..CardRules::EMPTY
};
