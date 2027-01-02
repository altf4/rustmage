pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 5),
    keywords: Keywords::FLYING,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEntersOrDies,
        targets: one(TargetRule::PERMANENT),
        program: &[Instruction::EXILE],
    }],
    ..CardRules::EMPTY
};
