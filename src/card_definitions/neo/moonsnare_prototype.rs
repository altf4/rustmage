const COLORLESS: Mana = [0, 0, 0, 0, 0, 1];

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[
        ActivatedAbility::untargeted(
            ActivationCost {
                additional: Some(AdditionalCost {
                    kind: EffectChoiceKind::TapPermanents(1),
                    filter: SacrificeFilter {
                        kinds: CREATURE_KIND | ARTIFACT_KIND,
                        ..SacrificeFilter::OTHER_CREATURE
                    },
                }),
                ..ActivationCost::TAP
            },
            &[Instruction::AddMana(ManaProduction::Fixed(COLORLESS))],
        ),
        ActivatedAbility {
            origin: ActivationOrigin::Hand,
            ..ActivatedAbility::battlefield(
                ActivationCost {
                    discard: true,
                    ..ActivationCost::mana(ManaCost::with_symbols(4, &[ChoiceColor::Blue]))
                },
                one(TargetRule::NONLAND_PERMANENT),
                &[Instruction::OwnerLibrary(OwnerLibraryChoice::TopOrBottom)],
            )
        },
    ],
    ..CardRules::EMPTY
};
