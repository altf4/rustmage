pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::AttachedAttacks,
        targets: TargetPlan::up_to(1, TargetRule::DEFENDING_CREATURE),
        program: &[
            Instruction::put_counters(Subject::Attached, CounterKind::PlusOne, 1),
            Instruction::Tap(Subject::Targets),
        ],
    }],
    activated: &[ActivatedAbility::equip(ManaCost::with_symbols(
        0,
        &[ChoiceColor::White],
    ))],

    ..CardRules::EMPTY
};
