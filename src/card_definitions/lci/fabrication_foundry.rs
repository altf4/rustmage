const TAP_MANA: ActivatedAbility =
    ActivatedAbility::tap(&[Instruction::AddMana(ManaProduction::Tagged {
        production: &ManaProduction::colored(ChoiceColor::White, 1),
        quality: &ManaQuality::restricted(ManaRestriction::ArtifactSpellOrArtifactActivation),
    })]);

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[
        TAP_MANA,
        ActivatedAbility {
            sorcery: true,
            ..ActivatedAbility::battlefield(
                ActivationCost {
                    additional: Some(AdditionalCost {
                        kind: EffectChoiceKind::ExilePermanentsForTargetManaValue { minimum: None },
                        filter: SacrificeFilter {
                            kinds: ARTIFACT_KIND,
                            ..SacrificeFilter::OTHER_CREATURE
                        },
                    }),
                    ..ActivationCost::mana_and_tap(ManaCost::with_symbols(2, &[ChoiceColor::White]))
                },
                one(TargetRule::in_your_graveyard(ARTIFACT_KIND)),
                &[Instruction::return_targets(ReturnSpec::OWNER)],
            )
        },
    ],
    ..CardRules::EMPTY
};
