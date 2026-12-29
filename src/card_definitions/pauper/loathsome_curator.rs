pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 4),
    keywords: Keywords::MENACE,
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::SelfEnters,
            targets: TargetPlan::NONE,
            program: &[Instruction::Exploit],
        },
        TriggeredAbility {
            condition: TriggerCondition::SelfExploits,
            targets: one(TargetRule::Object(ObjectTarget {
                kinds: CREATURE_KIND,
                max_mana: 3,
                ..ObjectTarget::OPPONENTS
            })),
            program: &[Instruction::DESTROY],
        },
    ],
    ..CardRules::EMPTY
};
