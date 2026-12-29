pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::Cycled {
            first_each_turn: false,
        },
        &[
            Instruction::may(1),
            Instruction::animate(
                Subject::Source,
                &AnimationSpec {
                    artifact: false,
                    creature_types: AnimationCreatureTypes::Additional(&["Dinosaur"]),
                    base: Some((5, 4)),
                    keywords: Keywords::TRAMPLE.union(Keywords::HASTE),
                    duration: AnimationDuration::EndOfTurn,
                },
            ),
        ],
    )],
    ..CardRules::EMPTY
};
