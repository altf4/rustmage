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
            cost: ActivationCost {
                colored: [1, 0, 0, 0, 0, 0],
                generic: 2,
                mana_component: true,
                additional: Some(AdditionalCost {
                    kind: EffectChoiceKind::ExilePermanentsForTargetManaValue { minimum: None },
                    filter: SacrificeFilter {
                        kinds: ARTIFACT_KIND,
                        ..SacrificeFilter::OTHER_CREATURE
                    },
                }),
                ..TAP_MANA.cost
            },
            targets: one(TargetRule::in_your_graveyard(ARTIFACT_KIND)),
            program: &[Instruction::return_targets(ReturnSpec::OWNER)],
            sorcery: true,
            ..TAP_MANA
        },
    ],
    ..CardRules::EMPTY
};
