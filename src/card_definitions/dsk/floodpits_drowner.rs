// Typed behavior from pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 1),
    keywords: Keywords::FLASH.union(Keywords::VIGILANCE),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: one(TargetRule::OPPOSING_CREATURE),
        program: &[
            Instruction::Tap(Subject::Targets),
            Instruction::put_counters(Subject::Targets, CounterKind::Stun, 1),
        ],
    }],
    activated: &[ActivatedAbility::battlefield(
        ActivationCost {
            tap: true,
            ..ActivationCost::mana(ManaCost::with_symbols(1, &[ChoiceColor::Blue]))
        },
        one(TargetRule::Filtered {
            base: &TargetRule::CREATURE,
            predicate: &TargetPredicate::HasCounter(CounterKind::Stun),
        }),
        &[Instruction::ShuffleSourceAndTargetIntoLibraries],
    )],
    ..CardRules::EMPTY
};
