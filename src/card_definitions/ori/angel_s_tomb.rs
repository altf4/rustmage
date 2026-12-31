pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::YOUR_CREATURE_ENTERS,
        &[
            Instruction::may(1),
            Instruction::ChangeForm {
                subject: Subject::Source,
                mode: AnimationTypeMode::AddCreature,
                spec: &AnimationSpec {
                    base: Some((3, 3)),
                    keywords: Keywords::FLYING,
                    creature_types: AnimationCreatureTypes::Named(&["Angel"]),
                    ..AnimationSpec::artifact(AnimationDuration::EndOfTurn)
                },
                colors: Some(colors::WHITE),
                base_size: None,
            },
        ],
    )],
    ..CardRules::EMPTY
};
