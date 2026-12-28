// Directly authored from the paired Oracle and pinned XMage sources.

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::Mill(PlayerSet::Controller, MillAmount::Fixed(3)),
            Instruction::may_return_from_graveyard(1 | 2),
        ],
    ),
    activated: &[ActivatedAbility {
        exhaust: false,
        guard: ActivationGuard::Always,
        origin: ActivationOrigin::Graveyard,
        cycling: false,
        cost: ActivationCost {
            additional: Some(AdditionalCost {
                kind: EffectChoiceKind::ExileSourceAndNamed {
                    name: "Say Its Name",
                    amount: 2,
                },
                filter: SacrificeFilter::ANY,
            }),
            ..ActivationCost::ZERO
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::SearchGraveyardHandAndOrLibrary(
            SearchFilter::Name("Altanak, the Thrice-Called"),
        )],
        sorcery: true,
        once_per_turn: false,
    }],
    ..CardRules::EMPTY
};
