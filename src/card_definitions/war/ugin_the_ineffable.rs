const REDUCTION: SpellReduction = SpellReduction {
    source_only: false,
    filter: CastFilter::Colorless,
    amount: SpellReductionAmount::Fixed(2),
    turn: CostTurn::Any,
    guard: StepGuard::Always,
};

const LOYALTY: ActivatedAbility = ActivatedAbility {
    sorcery: true,
    ..ActivatedAbility::untargeted(ActivationCost::loyalty(1), &[])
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
        ActivatedAbility {
            program: &[Instruction::ExileTopFaceDownCreateToken {
                token: Card(11154),
                departure: 0,
            }],
            ..LOYALTY
        },
        ActivatedAbility {
            cost: ActivationCost::loyalty(-3),
            targets: one(TargetRule::Filtered {
                base: &TargetRule::PERMANENT,
                predicate: &TargetPredicate::ColorCount(ColorCount::OtherThan(0)),
            }),
            program: &[Instruction::DESTROY],
            ..LOYALTY
        },
    ],
    ..CardRules::EMPTY
};
