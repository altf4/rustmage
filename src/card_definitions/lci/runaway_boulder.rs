pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: one(TargetRule::OPPOSING_CREATURE),
        program: &[Instruction::damage(6)],
    }],
    activated: &[ActivatedAbility::cycling(generic(2))],
    keywords: Keywords::FLASH,
    ..CardRules::EMPTY
};
