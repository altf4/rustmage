pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::up_to(usize::MAX, TargetRule::YOUR_CREATURE),
        &[
            Instruction::grow(Subject::Targets, 1, 0),
            Instruction::GrantUntilEndTurn { ability: 0 },
        ],
    ),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::Granted(&TriggerCondition::SelfDies),
        &[Instruction::draw(1)],
    )],
    ..CardRules::EMPTY
};
