pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::SelfEnters,
            targets: TargetPlan::up_to(2, TargetRule::CREATURE),
            program: &[Instruction::prevent_blocking(Subject::Targets)],
        },
        TriggeredAbility {
            condition: TriggerCondition::SelfCycled,
            targets: one(TargetRule::CREATURE),
            program: &[Instruction::prevent_blocking(Subject::Targets)],
        },
    ],
    activated: &[ActivatedAbility::cycling(ManaCost::with_symbols(
        1,
        &[ChoiceColor::Red],
    ))],
    ..CardRules::EMPTY
};
