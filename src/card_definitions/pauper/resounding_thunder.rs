pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(one(TargetRule::Any), &[Instruction::damage(3)]),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfCycled,
        targets: one(TargetRule::Any),
        program: &[Instruction::damage(6)],
    }],
    activated: &[ActivatedAbility::cycling(ManaCost::with_symbols(
        5,
        &[ChoiceColor::Black, ChoiceColor::Red, ChoiceColor::Green],
    ))],
    ..CardRules::EMPTY
};
