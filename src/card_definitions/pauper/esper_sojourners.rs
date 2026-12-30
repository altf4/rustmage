pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::SelfCycled,
            targets: one(TargetRule::PERMANENT),
            program: &[Instruction::may(1), Instruction::TapOrUntap],
        },
        TriggeredAbility {
            condition: TriggerCondition::SelfDies,
            targets: one(TargetRule::PERMANENT),
            program: &[Instruction::may(1), Instruction::TapOrUntap],
        },
    ],
    activated: &[ActivatedAbility::cycling(ManaCost::with_symbols(
        2,
        &[ChoiceColor::Blue],
    ))],
    ..CardRules::EMPTY
};
