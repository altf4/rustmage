pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    keywords: Keywords::HASTE,
    triggers: &[TriggeredAbility::attacks(&[
        Instruction::ExileControllerLibraryTopLinkedFaceDown(1),
    ])],
    activated: &[ActivatedAbility::untargeted(
        ActivationCost {
            additional: Some(AdditionalCost {
                kind: EffectChoiceKind::DiscardHand,
                filter: SacrificeFilter::ANY,
            }),
            ..ActivationCost::mana(ManaCost::with_symbols(0, &[ChoiceColor::Red]))
                .with_self_sacrifice()
        },
        &[Instruction::ReturnLinkedExileToHand],
    )],
    ..CardRules::EMPTY
};
