const REDUCTION: SpellReduction = SpellReduction {
    source_only: false,
    filter: CastFilter::Colorless,
    amount: SpellReductionAmount::Fixed(2),
    turn: CostTurn::Any,
    guard: StepGuard::Always,
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    extras: &CardExtras {
        starting_loyalty: 4,
        ..CardExtras::EMPTY
    },
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::CostReduction(REDUCTION)],
    }],
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::DelayedTargetEvent,
        &[Instruction::ReturnEventCardToHand],
    )],
    activated: &[
        ActivatedAbility::loyalty(
            1,
            TargetPlan::NONE,
            &[Instruction::ExileTopFaceDownCreateToken {
                token: Card(11154),
                departure: 0,
            }],
        ),
        ActivatedAbility::loyalty(
            -3,
            one(TargetRule::Filtered {
                base: &TargetRule::PERMANENT,
                predicate: &TargetPredicate::ColorCount(ColorCount::OtherThan(0)),
            }),
            &[Instruction::DESTROY],
        ),
    ],
    ..CardRules::EMPTY
};
