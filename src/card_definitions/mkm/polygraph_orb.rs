pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility::enters(&[
        Instruction::SelectLibrary(LibrarySelectionEffect::to_hand(
            LibraryLook::Fixed(4),
            LibrarySelectionSpec {
                count: LibrarySelectionCount::Fixed(2),
                filter: LibrarySelectionFilter::Any,
                optional: false,
                reveal: false,
                remainder: LibraryRemainder::Graveyard,
            },
        )),
        Instruction::lose_life(2),
    ])],
    activated: &[ActivatedAbility::untargeted(
        ActivationCost {
            additional: Some(AdditionalCost {
                kind: EffectChoiceKind::CollectEvidence(3),
                filter: SacrificeFilter::ANY,
            }),
            tap: true,
            ..ActivationCost::mana(generic(2))
        },
        &[
            Instruction::ChooseObjects {
                kind: EffectChoiceKind::SacrificeOrDiscard { nonland: false },
                players: PlayerSet::Opponent,
                filter: SacrificeFilter::CREATURE,
                amount: AmountValue::Fixed(1),
                optional_skip: Some(1),
            },
            Instruction::Skip(1),
            Instruction::LoseLife(PlayerSet::Opponent, AmountValue::Fixed(3)),
        ],
    )],
    ..CardRules::EMPTY
};
