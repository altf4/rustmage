// Authored from frozen Oracle; pinned XMage has no card-specific class.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[
        TriggeredAbility::enters(&[
            Instruction::draw(2),
            Instruction::DiscardTwoNonlandReflexive(1),
        ]),
        TriggeredAbility {
            condition: TriggerCondition::Reflexive,
            targets: TargetPlan::up_to(2, TargetRule::CREATURE),
            program: &[
                Instruction::UpToTargets(AmountValue::ReflexiveTargetLimit),
                Instruction::Tap(Subject::Targets),
                Instruction::put_counters(Subject::Targets, CounterKind::Stun, 1),
            ],
        },
    ],
    activated: &[ActivatedAbility {
        origin: ActivationOrigin::Graveyard,
        ..ActivatedAbility::untargeted(
            ActivationCost {
                exile_self: true,
                ..ActivationCost::mana(ManaCost::with_symbols(3, &[ChoiceColor::Blue; 2]))
            },
            &[Instruction::draw(2)],
        )
    }],
    ..CardRules::EMPTY
};
