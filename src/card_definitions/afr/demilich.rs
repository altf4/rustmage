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

const OWN_SPELLS: TargetRule = TargetRule::in_your_graveyard(4 | 8);

const GRAVE_COST: &[StaticAbilityGroup] = &[
    StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::CostReduction(CAST_DISCOUNT)],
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
                        kinds: 12,
                        ..SacrificeFilter::OTHER_CREATURE
                    },
                },
            },
        ],
    },
];

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 3),
    static_groups: GRAVE_COST,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfAttacks,
        targets: TargetPlan::up_to(1, OWN_SPELLS),
        program: &[Instruction::ExileTargetCopyCastPaid],
    }],
    ..CardRules::EMPTY
};
