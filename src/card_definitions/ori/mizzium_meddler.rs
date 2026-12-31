pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 4),
    keywords: Keywords::FLASH,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: one(TargetRule::Union(&[TargetRule::SPELL, TargetRule::ABILITY])),
        program: &[Instruction::ChangeOneStackTargetToSource],
    }],
    ..CardRules::EMPTY
};
