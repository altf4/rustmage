pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::Cycled {
            first_each_turn: false,
        },
        targets: TargetPlan::NONE,
        program: &[
            Instruction::May { skip: 1 },
            Instruction::AnimateSource(AnimationSpec {
                artifact: false,
                creature_types: AnimationCreatureTypes::Additional(&["Dinosaur"]),
                base: Some((5, 4)),
                keywords: Keywords::TRAMPLE.union(Keywords::HASTE),
                duration: AnimationDuration::EndOfTurn,
            }),
        ],
    }],
    ..CardRules::EMPTY
};
