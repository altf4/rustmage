pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    keywords: Keywords::FLASH.union(Keywords::FLYING),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: one(TargetRule::SpellManaValueAtMostControlledSubtype("Faerie")),
        program: &[Instruction::Counter],
    }],
    ..CardRules::EMPTY
};
