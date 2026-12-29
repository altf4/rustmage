pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 4),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: one(TargetRule::Object(ObjectTarget {
            kinds: CREATURE_KIND | ARTIFACT_KIND,
            max_mana: 3,
            ..ObjectTarget::OPPONENTS
        })),
        program: &[Instruction::ExileUntilSourceLeaves(ExileFollowUp::None)],
    }],
    extras: &CardExtras {
        toxic: 1,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
