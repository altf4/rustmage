pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::CREATURE),
        &[Instruction::grow(Subject::Targets, 4, 4)],
    ),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfCycled,
        targets: one(TargetRule::CREATURE),
        program: &[
            Instruction::may(1),
            Instruction::grow(Subject::Targets, 1, 1),
        ],
    }],
    activated: &[ActivatedAbility::cycling(ManaCost::with_symbols(
        2,
        &[ChoiceColor::Green],
    ))],
    ..CardRules::EMPTY
};
