pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[
        TriggeredAbility::untargeted(
            TriggerCondition::InterveningIf {
                guard: StepGuard::CreatureDied,
                event: &TriggerCondition::YOUR_END_STEP,
            },
            &[Instruction::LoseLife(
                PlayerSet::Opponent,
                AmountValue::Fixed(1),
            )],
        ),
        TriggeredAbility::untargeted(
            TriggerCondition::BecomesClassLevel(2),
            &[Instruction::SelectLibrary(LibrarySelectionEffect::to_hand(
                LibraryLook::Fixed(3),
                LibrarySelectionSpec {
                    count: LibrarySelectionCount::Fixed(1),
                    filter: LibrarySelectionFilter::Any,
                    optional: false,
                    reveal: false,
                    remainder: LibraryRemainder::Graveyard,
                },
            ))],
        ),
        TriggeredAbility::untargeted(
            TriggerCondition::When {
                guard: StepGuard::ClassLevelAtLeast(3),
                event: &TriggerCondition::YOUR_END_STEP,
            },
            &[Instruction::LoseLife(
                PlayerSet::Opponent,
                AmountValue::OpponentLifeLostThisTurn,
            )],
        ),
    ],
    activated: &[
        ActivatedAbility {
            guard: ActivationGuard::ClassLevelExactly(1),
            sorcery: true,
            ..ActivatedAbility::untargeted(
                ActivationCost::mana(ManaCost::with_symbols(1, &[ChoiceColor::Black])),
                &[Instruction::GainClassLevel(2)],
            )
        },
        ActivatedAbility {
            guard: ActivationGuard::ClassLevelExactly(2),
            sorcery: true,
            ..ActivatedAbility::untargeted(
                ActivationCost::mana(ManaCost::with_symbols(6, &[ChoiceColor::Black])),
                &[Instruction::GainClassLevel(3)],
            )
        },
    ],

    ..CardRules::EMPTY
};
