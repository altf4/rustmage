pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::SelfEnters,
            targets: one(TargetRule::ARTIFACT),
            program: &[Instruction::DESTROY],
        },
        TriggeredAbility::EVOKE_SACRIFICE,
    ],
    extras: &CardExtras::evoke(&[ManaCost::RED]),
    ..CardRules::EMPTY
};
