pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    triggers: &[
        TriggeredAbility::untargeted(
            TriggerCondition::SelfOffspring,
            &[Instruction::create_tokens(Card(5242), 1)],
        ),
        TriggeredAbility {
            condition: TriggerCondition::SelfEnters,
            targets: TargetPlan::up_to(1, TargetRule::CREATURE),
            program: &[
                Instruction::Tap(Subject::Targets),
                Instruction::put_counters(Subject::Targets, CounterKind::Stun, 1),
            ],
        },
    ],
    deck_limit: None,
    extras: &CardExtras {
        offspring_cost: Some(ManaCost::with_symbols(1, &[ChoiceColor::Blue])),
        offspring_copy: Some(Card(5242)),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
