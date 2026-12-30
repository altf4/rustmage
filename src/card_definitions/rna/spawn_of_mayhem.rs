// Direct typed behavior from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    extras: &CardExtras {
        spectacle_cost: Some(ManaCost::with_symbols(1, &[ChoiceColor::Black; 2])),
        ..CardExtras::EMPTY
    },
    keywords: Keywords::FLYING.union(Keywords::TRAMPLE),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::YOUR_UPKEEP,
        &[
            Instruction::damage_players(PlayerSet::Each, 1),
            Instruction::If {
                guard: StepGuard::at_most(StatValue::ControllerLife, 10),
                skip: 1,
            },
            Instruction::put_counters(Subject::Source, CounterKind::PlusOne, 1),
        ],
    )],
    ..CardRules::EMPTY
};
