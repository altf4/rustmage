pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Emblem,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::PermanentEntersYou {
            kinds: 2,
            nontoken: false,
            subtype: Some("Mountain"),
            include_source: false,
        },
        targets: one(TargetRule::Any),
        program: &[Instruction::Damage(4)],
    }],
    ..CardRules::EMPTY
};
