const LEGENDARY_DISCOUNT: SpellReduction = SpellReduction {
    filter: CastFilter::Legendary,
    source_only: false,
    turn: CostTurn::Any,
    guard: StepGuard::Always,
    amount: SpellReductionAmount::Fixed(1),
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 4),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::CostReduction(0, LEGENDARY_DISCOUNT)],
    }],
    activated: &[ActivatedAbility {
        origin: ActivationOrigin::Battlefield,
        guard: ActivationGuard::Always,
        cost: ActivationCost {
            additional: Some(AdditionalCost {
                kind: EffectChoiceKind::FilteredCost {
                    action: CostAction::ExileGraveyardCards(2),
                    any: &[CostMatch::Legendary],
                },
                filter: SacrificeFilter {
                    keywords: Keywords::NONE,
                    source_only: false,
                    kinds: 0,
                    nonland: false,
                    other: false,
                    tokens: None,
                    artifact_enchantment_or_token: false,
                    subtype: None,
                },
            }),
            ..ActivationCost::ZERO
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::GrantLegendaryGraveyardPlayThisTurn],
        sorcery: false,
        once_per_turn: false,
        cycling: false,
        exhaust: false,
    }],
    extras: &CardExtras {
        cost_reductions: &[LEGENDARY_DISCOUNT],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
