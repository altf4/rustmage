pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[
        TriggeredAbility::enters(&[Instruction::scry(2)]),
        TriggeredAbility::untargeted(
            TriggerCondition::YOUR_OTHER_ARTIFACT_ENTERS,
            &[Instruction::animate(
                Subject::Source,
                &AnimationSpec {
                    artifact: true,
                    creature_types: AnimationCreatureTypes::Additional(&["Phyrexian", "Eye"]),
                    base: Some((4, 4)),
                    ..AnimationSpec::UNTIL_END_OF_TURN
                },
            )],
        ),
    ],
    ..CardRules::EMPTY
};
