pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    activated: &[ActivatedAbility::untargeted(
        ActivationCost::mana(ManaCost::with_symbols(2, &[ChoiceColor::Green])),
        &[Instruction::SelectLibrary(LibrarySelectionEffect::to_hand(
            LibraryLook::Fixed(3),
            LibrarySelectionSpec {
                count: LibrarySelectionCount::Fixed(1),
                filter: LibrarySelectionFilter::Kinds(CREATURE_KIND),
                optional: true,
                reveal: true,
                remainder: LibraryRemainder::BottomAny,
            },
        ))],
    )],
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::InterveningIf {
            guard: StepGuard::NoSpellsCastLastTurn,
            event: &TriggerCondition::EACH_UPKEEP,
        },
        &[Instruction::TransformSource],
    )],
    extras: &CardExtras::TRANSFORMING,
    ..CardRules::EMPTY
};
