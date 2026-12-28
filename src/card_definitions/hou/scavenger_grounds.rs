const COLORLESS: ActivatedAbility = ActivatedAbility {
    origin: ActivationOrigin::Battlefield,
    guard: ActivationGuard::Always,
    cost: ActivationCost {
        tap: true,
        ..ActivationCost::ZERO
    },
    targets: TargetPlan::NONE,
    program: &[Instruction::AddMana(ManaProduction::Fixed([
        0, 0, 0, 0, 0, 1,
    ]))],
    sorcery: false,
    cycling: false,
    exhaust: false,
    once_per_turn: false,
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Land,
    activated: &[
        COLORLESS,
        ActivatedAbility {
            cost: ActivationCost {
                generic: 2,
                mana_component: true,
                additional: Some(AdditionalCost {
                    kind: EffectChoiceKind::Sacrifice,
                    filter: SacrificeFilter {
                        kinds: 0,
                        nonland: false,
                        other: false,
                        source_only: false,
                        keywords: Keywords::NONE,
                        tokens: None,
                        artifact_enchantment_or_token: false,
                        subtype: Some("Desert"),
                    },
                }),
                ..COLORLESS.cost
            },
            targets: TargetPlan::NONE,
            program: &[Instruction::ExileGraveyard(PlayerSet::Each)],
            sorcery: false,
            ..COLORLESS
        },
    ],
    ..CardRules::EMPTY
};
