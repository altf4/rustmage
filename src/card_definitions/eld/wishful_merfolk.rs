pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 2),
    keywords: Keywords::DEFENDER,
    activated: &[ActivatedAbility::untargeted(
        ActivationCost::mana(ManaCost::with_symbols(1, &[ChoiceColor::Blue])),
        &[
            Instruction::RemoveKeywords {
                subject: Subject::Source,
                keywords: Keywords::DEFENDER,
            },
            Instruction::ChangeForm {
                subject: Subject::Source,
                mode: AnimationTypeMode::PreserveCardTypes,
                spec: &AnimationSpec {
                    artifact: false,
                    creature_types: AnimationCreatureTypes::Named(&["Human"]),
                    base: None,
                    keywords: Keywords::NONE,
                    duration: AnimationDuration::EndOfTurn,
                },
                colors: None,
                base_size: None,
            },
        ],
    )],
    ..CardRules::EMPTY
};
