const PAIR: MeldPair = MeldPair {
    source: Card::from_catalogue_id(6933),
    partner: Card::from_catalogue_id(6901),
    combined: Card::from_catalogue_id(6934),
};
const DISCOUNT: SpellReduction = SpellReduction {
    source_only: false,
    filter: CastFilter::AnyOf(&[CastFilter::Artifact, CastFilter::InstantSorcery]),
    amount: SpellReductionAmount::Fixed(1),
    turn: CostTurn::Any,
    guard: StepGuard::Always,
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 4),
    activated: &[ActivatedAbility {
        exhaust: false,
        guard: ActivationGuard::Always,
        origin: ActivationOrigin::Battlefield,
        cycling: false,
        cost: ActivationCost {
            generic: 7,
            colored: [0, 0, 0, 0, 0, 0],
            mana_component: true,
            ..ActivationCost::ZERO
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::MeldIfOwned(
            PAIR,
            MeldCondition::OwnedPair(rustmage_core::PermanentType::Artifact),
        )],
        sorcery: true,
        once_per_turn: false,
    }],
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::CostReduction(0, DISCOUNT)],
    }],
    extras: &CardExtras {
        cost_reductions: &[DISCOUNT],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
