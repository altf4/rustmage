const AFFINITY: SpellReduction = SpellReduction {
    source_only: true,
    filter: CastFilter::Any,
    amount: SpellReductionAmount::Stat {
        value: StatValue::ControlledSnow(LAND_KIND),
        factor: 1,
    },
    turn: CostTurn::Any,
    guard: StepGuard::Always,
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(8, 8),
    extras: &CardExtras {
        snow: true,
        ..CardExtras::EMPTY
    },
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::CostReduction(AFFINITY)],
    }],
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: one(TargetRule::OPPONENT),
        program: &[Instruction::PreventKindsUntapInTargetPlayersNextStep(
            CREATURE_KIND | ARTIFACT_KIND,
        )],
    }],
    activated: &[ActivatedAbility::untargeted(
        ActivationCost {
            additional: Some(AdditionalCost {
                kind: EffectChoiceKind::ReturnSnowLands(3),
                filter: SacrificeFilter::LAND,
            }),
            ..ActivationCost::ZERO
        },
        &[Instruction::ReturnSourceToHand(TargetZone::Battlefield)],
    )],
    ..CardRules::EMPTY
};
