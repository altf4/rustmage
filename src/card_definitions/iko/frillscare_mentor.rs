pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 2),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: one(TargetRule::Filtered {
            base: &TargetRule::YOUR_CREATURE,
            predicate: &TargetPredicate::WithoutSubtype("Human"),
        }),
        program: &[Instruction::put_counters(
            Subject::Targets,
            CounterKind::Menace,
            1,
        )],
    }],
    activated: &[ActivatedAbility::untargeted(
        ActivationCost {
            tap: true,
            ..ActivationCost::mana(ManaCost::with_symbols(2, &[ChoiceColor::Red]))
        },
        &[Instruction::put_group_counters(
            BattlefieldGroup::Creatures(&[CreatureFilter {
                keyword: Keywords::MENACE,
                ..CreatureFilter::YOURS
            }]),
            CounterKind::PlusOne,
            1,
        )],
    )],
    ..CardRules::EMPTY
};
