pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 1),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfTurnedFaceUp,
        targets: one(TargetRule::Filtered {
            base: &TargetRule::YOUR_CREATURE,
            predicate: &TargetPredicate::OtherThanSource,
        }),
        program: &[Instruction::put_counters(
            Subject::Targets,
            CounterKind::PlusOne,
            1,
        )],
    }],
    extras: &CardExtras {
        morph: Some(MorphSpec {
            mana: ManaCost::with_symbols(3, &[ChoiceColor::Green]),
            megamorph: true,
        }),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
