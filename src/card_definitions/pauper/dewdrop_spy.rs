pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    keywords: Keywords::FLASH.union(Keywords::FLYING),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: one(TargetRule::PLAYER),
        program: &[Instruction::LookAtLibraryTops(PlayerSet::Targeted)],
    }],
    ..CardRules::EMPTY
};
