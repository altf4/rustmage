pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::up_to(4, TargetRule::CREATURE),
        &[Instruction::Tap(Subject::Targets)],
    ),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfCycled,
        targets: one(TargetRule::CREATURE),
        program: &[Instruction::may(1), Instruction::Tap(Subject::Targets)],
    }],
    activated: &[ActivatedAbility::cycling(ManaCost::with_symbols(
        1,
        &[ChoiceColor::Blue],
    ))],
    ..CardRules::EMPTY
};
