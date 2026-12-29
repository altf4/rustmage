pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 3),
    keywords: Keywords::hexproof_from_color(ChoiceColor::Black),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SourceCombatDamagePlayerOrPlaneswalker,
        targets: TargetPlan::NONE,
        program: &[Instruction::SelectLibrary(LibrarySelectionEffect::to_hand(
            LibraryLook::Amount(AmountValue::DamageEventAmount),
            LibrarySelectionSpec {
                count: LibrarySelectionCount::Fixed(1),
                filter: LibrarySelectionFilter::AnyOf(&[
                    LibrarySelectionFilter::Kinds(CREATURE_KIND),
                    LibrarySelectionFilter::AllOf(&[
                        LibrarySelectionFilter::Kinds(PLANESWALKER_KIND),
                        LibrarySelectionFilter::Subtype("Garruk"),
                    ]),
                ]),
                optional: true,
                reveal: true,
                remainder: LibraryRemainder::BottomRandom,
            },
        ))],
    }],
    ..CardRules::EMPTY
};
