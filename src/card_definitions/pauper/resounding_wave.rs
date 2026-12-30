pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(one(TargetRule::PERMANENT), &[Instruction::RETURN_TO_HAND]),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfCycled,
        targets: TargetPlan::exactly(2, TargetRule::PERMANENT),
        program: &[Instruction::RETURN_TO_HAND],
    }],
    activated: &[ActivatedAbility::cycling(ManaCost::with_symbols(
        5,
        &[ChoiceColor::White, ChoiceColor::Blue, ChoiceColor::Black],
    ))],
    ..CardRules::EMPTY
};
