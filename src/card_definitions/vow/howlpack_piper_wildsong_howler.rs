pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    activated: &[ActivatedAbility {
        sorcery: true,
        ..ActivatedAbility::untargeted(
            ActivationCost {
                tap: true,
                ..ActivationCost::mana(ManaCost::with_symbols(1, &[ChoiceColor::Green]))
            },
            &[
                Instruction::CaptureEntryResult,
                Instruction::PutHandFiltered {
                    filter: SearchFilter::Creature,
                    skip: 2,
                },
                Instruction::IfEntryResultSubtype {
                    subtypes: &["Wolf", "Werewolf"],
                    skip: 1,
                },
                Instruction::Untap(Subject::Source),
            ],
        )
    }],
    extras: &CardExtras {
        transforming_double_face: true,
        bound_face: Some(DayNight::Day),
        uncounterable: true,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
