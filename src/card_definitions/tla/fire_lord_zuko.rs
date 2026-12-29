use crate::engine::Zone;

const COUNTERS: &[Instruction] = &[Instruction::put_group_counters(
    BattlefieldGroup::YOUR_CREATURES,
    CounterKind::PlusOne,
    1,
)];

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 4),
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::SelfAttacks,
            targets: TargetPlan::NONE,
            program: &[Instruction::AddCombatRed(AmountValue::SourcePower)],
        },
        TriggeredAbility {
            condition: TriggerCondition::CastFromExile(&TriggerCondition::SpellCast {
                relation: CastRelation::You,
                filter: CastFilter::Any,
                ordinal: None,
            }),
            targets: TargetPlan::NONE,
            program: COUNTERS,
        },
        TriggeredAbility {
            condition: TriggerCondition::ControlledPermanentEntersFrom(Zone::Exile),
            targets: TargetPlan::NONE,
            program: COUNTERS,
        },
    ],
    ..CardRules::EMPTY
};
