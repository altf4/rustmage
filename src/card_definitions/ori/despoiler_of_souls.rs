// Direct typed behavior from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 1),
    keywords: Keywords::CANT_BLOCK,
    activated: &[ActivatedAbility {
        origin: ActivationOrigin::Graveyard,
        ..ActivatedAbility::untargeted(
            ActivationCost {
                additional: Some(AdditionalCost {
                    kind: EffectChoiceKind::ExileGraveyardCards(2),
                    filter: SacrificeFilter::OTHER_CREATURE,
                }),
                ..ActivationCost::mana(ManaCost::with_symbols(0, &[ChoiceColor::Black; 2]))
            },
            &[
                Instruction::If {
                    guard: StepGuard::SourceInYourGraveyard,
                    skip: 1,
                },
                Instruction::ReturnSource(ReturnSpec::OWNER),
            ],
        )
    }],
    ..CardRules::EMPTY
};
