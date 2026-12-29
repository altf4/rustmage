const TOUGHNESS_DISCOUNT: SpellReduction = SpellReduction {
    source_only: true,
    filter: CastFilter::Any,
    amount: SpellReductionAmount::Stat {
        value: StatValue::ControlledTotalCreatureToughness,
        factor: 1,
    },
    turn: CostTurn::Any,
    guard: StepGuard::Always,
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 15),
    keywords: Keywords::DEFENDER,
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::CostReduction(TOUGHNESS_DISCOUNT)],
    }],
    activated: &[ActivatedAbility::battlefield(
        ActivationCost::mana(ManaCost::with_symbols(2, &[ChoiceColor::Blue; 2])),
        one(TargetRule::YOUR_CREATURE),
        &[
            Instruction::grow(Subject::Targets, 1, 0),
            Instruction::GrantTargetTriggerUntilEndOfTurn(0),
            Instruction::TargetsAttackWithoutDefenderThisTurn,
        ],
    )],
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::Granted(&TriggerCondition::COMBAT_DAMAGE_TO_PLAYER),
        &[Instruction::Draw(
            PlayerSet::Controller,
            AmountValue::SourceToughness,
        )],
    )],
    ..CardRules::EMPTY
};
