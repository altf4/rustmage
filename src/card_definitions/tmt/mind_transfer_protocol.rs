// Direct typed behavior from complete pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::ARTIFACT_OR_CREATURE),
        &[
            Instruction::animate(
                Subject::Targets,
                &AnimationSpec {
                    artifact: true,
                    base: Some((4, 5)),
                    ..AnimationSpec::UNTIL_END_OF_TURN
                },
            ),
            Instruction::draw(1),
        ],
    ),
    ..CardRules::EMPTY
};
