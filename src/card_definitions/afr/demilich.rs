const CAST_DISCOUNT: SpellReduction = SpellReduction {
    source_only: true,
    filter: CastFilter::Any,
    turn: CostTurn::Any,
    guard: StepGuard::Always,
    amount: SpellReductionAmount::ColoredStat {
        color: ChoiceColor::Blue,
        value: StatValue::InstantSorcerySpellsCastThisTurn,
        factor: 1,
    },
};

const OWN_SPELLS: TargetRule = TargetRule::Object {
    zone: TargetZone::Graveyard,
    kinds: 12,
    relation: 0,
    other: false,
    nonland: false,
    tapped: false,
    min_mana: 0,
    max_mana: u32::MAX,
};

const GRAVE_COST: &[StaticAbilityGroup] = &[
    StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::CostReduction(0, CAST_DISCOUNT)],
    },
    StaticAbilityGroup {
        line: 2,
        first_layer: AbilityLayer::Rule,
        fragments: &[
            StaticAbilityFragment::SelfGraveyardCastWithAdditionalCosts {
                life: 0,
                additional: AdditionalCost {
                    kind: EffectChoiceKind::ExileGraveyardCards(4),
                    filter: SacrificeFilter {
                        keywords: Keywords::NONE,
                        source_only: false,
                        kinds: 12,
                        nonland: false,
                        other: true,
                        tokens: None,
                        artifact_enchantment_or_token: false,
                        subtype: None,
                    },
                },
            },
        ],
    },
];

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 3),
    static_groups: GRAVE_COST,
    extras: &CardExtras {
        cost_reductions: &[CAST_DISCOUNT],
        static_ability_groups: GRAVE_COST,
        ..CardExtras::EMPTY
    },
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfAttacks,
        targets: TargetPlan::Single(TargetSpec {
            rule: OWN_SPELLS,
            min: 0,
            max: 1,
        }),
        program: &[Instruction::ExileTargetCopyCastPaid],
    }],
    ..CardRules::EMPTY
};
