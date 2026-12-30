pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(13, 13),
    keywords: Keywords::FLYING.union(Keywords::TRAMPLE),
    static_groups: &[
        StaticAbilityGroup {
            line: 0,
            first_layer: AbilityLayer::Rule,
            fragments: &[StaticAbilityFragment::CostReduction(SpellReduction {
                source_only: true,
                filter: CastFilter::Any,
                amount: SpellReductionAmount::Stat {
                    value: StatValue::CONTROLLER_GRAVEYARD_CARD_TYPES,
                    factor: 1,
                },
                turn: CostTurn::Any,
                guard: StepGuard::Always,
            })],
        },
        StaticAbilityGroup {
            line: 1,
            first_layer: AbilityLayer::Ability,
            fragments: &[StaticAbilityFragment::ProtectionFrom(
                ProtectionQuality::Instants,
            )],
        },
    ],
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfCast,
        targets: one(TargetRule::OPPONENT),
        program: &[Instruction::ControlTargetPlayerNextTurnWithFollowUp],
    }],
    ..CardRules::EMPTY
};
