// Directly authored from the paired Oracle and pinned XMage sources.

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::mill(PlayerSet::Controller, 3),
            Instruction::may_return_from_graveyard(CREATURE_KIND | LAND_KIND),
        ],
    ),
    activated: &[ActivatedAbility {
        origin: ActivationOrigin::Graveyard,
        sorcery: true,
        ..ActivatedAbility::untargeted(
            ActivationCost {
                additional: Some(AdditionalCost {
                    kind: EffectChoiceKind::ExileSourceAndNamed {
                        name: "Say Its Name",
                        amount: 2,
                    },
                    filter: SacrificeFilter::ANY,
                }),
                ..ActivationCost::ZERO
            },
            &[Instruction::SearchGraveyardHandAndOrLibrary(
                SearchFilter::Name("Altanak, the Thrice-Called"),
            )],
        )
    }],
    ..CardRules::EMPTY
};
