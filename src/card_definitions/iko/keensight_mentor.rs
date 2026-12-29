pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 4),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: one(TargetRule::Filtered {
            base: &TargetRule::YOUR_CREATURE,
            predicate: &TargetPredicate::WithoutSubtype("Human"),
        }),
        program: &[Instruction::put_counters(
            Subject::Targets,
            CounterKind::Vigilance,
            1,
        )],
    }],
    activated: &[ActivatedAbility::untargeted(
        ActivationCost {
            tap: true,
            ..ActivationCost::mana(ManaCost::with_symbols(1, &[ChoiceColor::White]))
        },
        &[Instruction::put_group_counters(
            BattlefieldGroup::Creatures(&[CreatureFilter {
                keyword: Keywords::VIGILANCE,
                ..CreatureFilter::YOURS
            }]),
            CounterKind::PlusOne,
            1,
        )],
    )],
    ..CardRules::EMPTY
};
