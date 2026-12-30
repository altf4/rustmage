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
                    creature_types: AnimationCreatureTypes::Named(&["Human"]),
                    ..AnimationSpec::UNTIL_END_OF_TURN
                },
                colors: None,
                base_size: None,
            },
        ],
    )],
    ..CardRules::EMPTY
};
