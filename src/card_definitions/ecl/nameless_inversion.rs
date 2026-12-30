// Direct typed behavior from the pinned Oracle and complete XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::CREATURE),
        &[
            Instruction::grow(Subject::Targets, 3, -3),
            Instruction::ChangeForm {
                subject: Subject::Targets,
                mode: AnimationTypeMode::PreserveCardTypes,
                spec: &AnimationSpec {
                    creature_types: AnimationCreatureTypes::Named(&[]),
                    ..AnimationSpec::UNTIL_END_OF_TURN
                },
                colors: None,
                base_size: None,
            },
        ],
    ),
    keywords: Keywords::CHANGELING,
    ..CardRules::EMPTY
};
