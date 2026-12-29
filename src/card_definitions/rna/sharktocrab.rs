pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    activated: &[ActivatedAbility::untargeted(
        ActivationCost::mana(ManaCost::with_symbols(
            2,
            &[ChoiceColor::Blue, ChoiceColor::Green],
        )),
        &[Instruction::Adapt(1)],
    )],
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfCountersAdded {
            kind: CounterKind::PlusOne,
            controller_only: false,
        },
        targets: one(TargetRule::OPPOSING_CREATURE),
        program: &[
            Instruction::Tap(Subject::Targets),
            Instruction::PreventNextControllerUntap(Subject::Targets),
        ],
    }],
    ..CardRules::EMPTY
};
