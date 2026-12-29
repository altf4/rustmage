pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::YOUR_OTHER_ARTIFACT_ENTERS,
        &[
            Instruction::may(1),
            Instruction::animate(
                Subject::Source,
                &AnimationSpec {
                    artifact: true,
                    creature_types: AnimationCreatureTypes::Named(&["Bird"]),
                    base: Some((2, 2)),
                    keywords: Keywords::FLYING,
                    duration: AnimationDuration::EndOfTurn,
                },
            ),
        ],
    )],
    activated: &[ActivatedAbility::untargeted(
        ActivationCost::mana(ManaCost::with_symbols(0, &[ChoiceColor::White])),
        &[Instruction::animate(
            Subject::Source,
            &AnimationSpec {
                artifact: true,
                creature_types: AnimationCreatureTypes::Named(&["Bird"]),
                base: Some((2, 2)),
                keywords: Keywords::FLYING,
                duration: AnimationDuration::EndOfTurn,
            },
        )],
    )],
    ..CardRules::EMPTY
};
