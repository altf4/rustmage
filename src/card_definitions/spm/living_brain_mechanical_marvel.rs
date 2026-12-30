pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::YOUR_BEGINNING_OF_COMBAT,
        targets: one(TargetRule::Filtered {
            base: &TargetRule::your_permanent(ARTIFACT_KIND),
            predicate: &TargetPredicate::WithoutSubtype("Equipment"),
        }),
        program: &[
            Instruction::animate(
                Subject::Targets,
                &AnimationSpec {
                    artifact: true,
                    base: Some((3, 3)),
                    ..AnimationSpec::UNTIL_END_OF_TURN
                },
            ),
            Instruction::Untap(Subject::Targets),
        ],
    }],
    ..CardRules::EMPTY
};
