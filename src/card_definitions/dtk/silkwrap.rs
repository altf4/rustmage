pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: one(TargetRule::Object(ObjectTarget {
            kinds: CREATURE_KIND,
            max_mana: 3,
            ..ObjectTarget::OPPONENTS
        })),
        program: &[Instruction::ExileUntilSourceLeaves(ExileFollowUp::None)],
    }],
    ..CardRules::EMPTY
};
