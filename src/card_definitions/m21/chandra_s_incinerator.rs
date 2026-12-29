pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(6, 6),
    keywords: Keywords::TRAMPLE,
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::CostReduction(SpellReduction {
            source_only: true,
            filter: CastFilter::Any,
            turn: CostTurn::Any,
            guard: StepGuard::Always,
            amount: SpellReductionAmount::Stat {
                value: StatValue::OpponentNoncombatDamageReceivedThisTurn,
                factor: 1,
            },
        })],
    }],
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::PlayerDamaged {
            subject: DamageSubject::ControlledNoncombatSources,
            combat_only: false,
            opponent_only: true,
            one_or_more: false,
        },
        targets: one(TargetRule::permanent(
            CREATURE_KIND | PLANESWALKER_KIND,
            TargetRelation::DamagedPlayer,
        )),
        program: &[Instruction::damage_amount(AmountValue::DamageEventAmount)],
    }],
    ..CardRules::EMPTY
};
