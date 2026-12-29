pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(6, 1),
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::SelfLeaves,
            targets: one(TargetRule::CREATURE),
            program: &[Instruction::damage(6)],
        },
        TriggeredAbility::EVOKE_SACRIFICE,
    ],
    extras: &CardExtras::evoke(&[ManaCost::with_symbols(1, &[ChoiceColor::Red; 2])]),
    ..CardRules::EMPTY
};
