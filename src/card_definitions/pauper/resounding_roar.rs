pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::CREATURE),
        &[Instruction::grow(Subject::Targets, 3, 3)],
    ),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfCycled,
        targets: one(TargetRule::CREATURE),
        program: &[Instruction::grow(Subject::Targets, 6, 6)],
    }],
    activated: &[ActivatedAbility::cycling(ManaCost::with_symbols(
        5,
        &[ChoiceColor::White, ChoiceColor::Red, ChoiceColor::Green],
    ))],
    ..CardRules::EMPTY
};
