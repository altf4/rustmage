pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: one(TargetRule::Object(ObjectTarget {
            kinds: CREATURE_KIND,
            tapped: true,
            ..ObjectTarget::OPPONENTS
        })),
        program: &[Instruction::ExileUntilSourceLeaves(ExileFollowUp::None)],
    }],
    keywords: Keywords::FLASH,
    ..CardRules::EMPTY
};
