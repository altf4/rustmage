pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 5),
    keywords: Keywords::FLASH,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::enters_you(EntryPredicate::SourceOr(&EntryPredicate::subtypes(&[
            "Vampire",
        ]))),
        &[Instruction::ExileEachTopWithCollectionCounter],
    )],
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::PlayCollectedExileOnceEachTurn],
    }],
    extras: &CardExtras {
        cost_alternatives: &[
            ManaCost::with_symbols(2, &[ChoiceColor::Black; 3]),
            ManaCost::with_symbols(
                2,
                &[ChoiceColor::Blue, ChoiceColor::Black, ChoiceColor::Black],
            ),
            ManaCost::with_symbols(
                2,
                &[ChoiceColor::Blue, ChoiceColor::Black, ChoiceColor::Red],
            ),
        ],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
