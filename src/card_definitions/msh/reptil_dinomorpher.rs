// Direct typed behavior from the complete pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 2),
    activated: &[
        ActivatedAbility::untargeted(
            ActivationCost::mana(generic(3)),
            &[Instruction::ChangeForm {
                subject: Subject::Source,
                mode: AnimationTypeMode::PreserveCardTypes,
                spec: &AnimationSpec {
                    artifact: false,
                    creature_types: AnimationCreatureTypes::Named(&["Dinosaur", "Hero"]),
                    base: Some((3, 5)),
                    keywords: Keywords::REACH.union(Keywords::VIGILANCE),
                    duration: AnimationDuration::EndOfTurn,
                },
                colors: None,
                base_size: None,
            }],
        ),
        ActivatedAbility::untargeted(
            ActivationCost::mana(generic(6)),
            &[Instruction::ChangeForm {
                subject: Subject::Source,
                mode: AnimationTypeMode::PreserveCardTypes,
                spec: &AnimationSpec {
                    artifact: false,
                    creature_types: AnimationCreatureTypes::Named(&["Dinosaur", "Hero"]),
                    base: Some((6, 6)),
                    keywords: Keywords::TRAMPLE,
                    duration: AnimationDuration::EndOfTurn,
                },
                colors: None,
                base_size: None,
            }],
        ),
    ],
    ..CardRules::EMPTY
};
