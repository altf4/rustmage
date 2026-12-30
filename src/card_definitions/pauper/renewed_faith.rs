pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(TargetPlan::NONE, &[Instruction::gain_life(6)]),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SelfCycled,
        &[Instruction::may(1), Instruction::gain_life(2)],
    )],
    activated: &[ActivatedAbility::cycling(ManaCost::with_symbols(
        1,
        &[ChoiceColor::White],
    ))],
    ..CardRules::EMPTY
};
