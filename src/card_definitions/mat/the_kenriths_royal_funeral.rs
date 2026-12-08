const LEGENDARY_CREATURES: TargetSpec = TargetSpec {
    rule: TargetRule::Filtered {
        base: &TargetRule::Object {
            zone: TargetZone::Graveyard,
            kinds: 1,
            relation: 0,
            other: false,
            nonland: false,
            tapped: false,
            min_mana: 0,
            max_mana: u32::MAX,
        },
        predicate: &TargetPredicate::Legendary,
    },
    min: 0,
    max: 2,
};

const LEGENDARY_DISCOUNT: SpellReduction = SpellReduction {
    source_only: false,
    filter: CastFilter::Legendary,
    amount: SpellReductionAmount::Stat {
        value: StatValue::LinkedExileCardCount,
        factor: 1,
    },
    turn: CostTurn::Any,
    guard: StepGuard::Always,
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::Single(LEGENDARY_CREATURES),
        program: &[
            Instruction::ExileTargetsLinkedRememberGreatestManaValue,
            Instruction::DrawAndLoseLife(AmountValue::RememberedCount),
        ],
    }],
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::CostReduction(0, LEGENDARY_DISCOUNT)],
    }],
    extras: &CardExtras {
        cost_reductions: &[LEGENDARY_DISCOUNT],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
