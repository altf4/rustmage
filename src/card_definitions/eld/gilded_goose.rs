const FOOD: Instruction = Instruction::CreateTokens {
    token: Card::from_catalogue_id(5246),
    amount: 1,
    tapped: false,
};
const MAKE_FOOD: ActivatedAbility = ActivatedAbility {
    origin: ActivationOrigin::Battlefield,
    guard: ActivationGuard::Always,
    cost: ActivationCost {
        generic: 1,
        colored: [0, 0, 0, 0, 1, 0],
        mana_component: true,
        tap: true,
        ..ActivationCost::ZERO
    },
    targets: TargetPlan::NONE,
    program: &[FOOD],
    cycling: false,
    exhaust: false,
    once_per_turn: false,
    sorcery: false,
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(0, 2),
    keywords: Keywords::FLYING,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::NONE,
        program: &[FOOD],
    }],
    activated: &[
        MAKE_FOOD,
        ActivatedAbility {
            cost: ActivationCost {
                tap: true,
                additional: Some(AdditionalCost {
                    kind: EffectChoiceKind::Sacrifice,
                    filter: SacrificeFilter {
                        subtype: Some("Food"),
                        kinds: 0,
                        tokens: None,
                        keywords: Keywords::NONE,
                        nonland: false,
                        source_only: false,
                        other: false,
                        artifact_enchantment_or_token: false,
                    },
                }),
                ..ActivationCost::ZERO
            },
            program: &[Instruction::AddMana(ManaProduction::any_color(1))],
            ..MAKE_FOOD
        },
    ],
    ..CardRules::EMPTY
};
