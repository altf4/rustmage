pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfAttacks,
        targets: one(TargetRule::OTHER_CREATURE_YOU_CONTROL),
        program: &[Instruction::grow(Subject::Targets, 1, 1)],
    }],
    activated: &[ActivatedAbility::unearth(ManaCost::with_symbols(
        0,
        &[ChoiceColor::White],
    ))],
    ..CardRules::EMPTY
};
