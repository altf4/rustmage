pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 1),

    keywords: Keywords::FLASH.union(Keywords::FLYING),
    triggers: &[
        TriggeredAbility::EXPLOIT,
        TriggeredAbility {
            condition: TriggerCondition::SelfExploits,
            targets: one(TargetRule::spell(CREATURE_KIND)),
            program: &[Instruction::Counter],
        },
    ],
    ..CardRules::EMPTY
};
