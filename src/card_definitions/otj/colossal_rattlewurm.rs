pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(6, 5),
    keywords: Keywords::TRAMPLE,
    activated: &[ActivatedAbility {
        origin: ActivationOrigin::Graveyard,
        ..ActivatedAbility::untargeted(
            ActivationCost {
                exile_self: true,
                ..ActivationCost::mana(ManaCost::with_symbols(1, &[ChoiceColor::Green]))
            },
            &[Instruction::search(SearchSpec::to_battlefield(
                SearchFilter::Subtype("Desert"),
                1,
                true,
            ))],
        )
    }],
    extras: &CardExtras {
        self_cast_timing: Some(SelfCastTiming::FlashWhileControlSubtype("Desert")),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
