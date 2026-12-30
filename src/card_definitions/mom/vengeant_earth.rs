// Directly authored from the pinned Oracle and XMage implementation.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::your_permanent(CREATURE_KIND | LAND_KIND)),
        &[
            Instruction::animate(
                Subject::Targets,
                &AnimationSpec {
                    creature_types: AnimationCreatureTypes::Additional(&["Elemental"]),
                    base: Some((4, 4)),
                    keywords: Keywords::HASTE,
                    ..AnimationSpec::UNTIL_END_OF_TURN
                },
            ),
            Instruction::RequireSubjectBlocked {
                subject: Subject::Targets,
            },
        ],
    ),
    ..CardRules::EMPTY
};
