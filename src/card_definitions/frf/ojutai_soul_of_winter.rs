pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 6),
    keywords: Keywords::FLYING.union(Keywords::VIGILANCE),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::ControlledSubtypeAttacks {
            subtype: "Dragon",
            exclude: false,
        },
        targets: one(TargetRule::Object(ObjectTarget {
            nonland: true,
            ..ObjectTarget::OPPONENTS
        })),
        program: &[
            Instruction::Tap(Subject::Targets),
            Instruction::PreventNextControllerUntap(Subject::Targets),
        ],
    }],
    ..CardRules::EMPTY
};
