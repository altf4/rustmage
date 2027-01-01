pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    activated: &[
        ActivatedAbility::battlefield(
            ActivationCost {
                additional: Some(AdditionalCost {
                    kind: EffectChoiceKind::SacrificeXPermanents,
                    filter: SacrificeFilter::OTHER_CREATURE,
                }),
                ..ActivationCost::mana_and_tap(ManaCost::with_symbols(
                    3,
                    &[ChoiceColor::Black, ChoiceColor::Black],
                ))
            },
            TargetPlan::up_to(usize::MAX, TargetRule::in_your_graveyard(CREATURE_KIND)),
            &[
                Instruction::TargetsExactlyX,
                Instruction::return_targets(ReturnSpec::YOUR_CONTROL),
            ],
        ),
        ActivatedAbility {
            origin: ActivationOrigin::Graveyard,
            ..ActivatedAbility::untargeted(
                ActivationCost::mana(ManaCost::with_symbols(
                    5,
                    &[ChoiceColor::Black, ChoiceColor::Black],
                )),
                &[Instruction::PutSourceInLibrary {
                    origin: crate::engine::Zone::Graveyard,
                    position: LibraryPosition::TOP,
                }],
            )
        },
    ],
    ..CardRules::EMPTY
};
