use crate::engine::Zone;

const COUNTERS: &[Instruction] = &[Instruction::put_group_counters(
    BattlefieldGroup::YOUR_CREATURES,
    CounterKind::PlusOne,
    1,
)];

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 4),
    triggers: &[
        TriggeredAbility::attacks(&[Instruction::AddCombatRed(AmountValue::SourcePower)]),
        TriggeredAbility::untargeted(
            TriggerCondition::CastFromExile(&TriggerCondition::SpellCast {
                relation: CastRelation::You,
                filter: CastFilter::Any,
                ordinal: None,
            }),
            COUNTERS,
        ),
        TriggeredAbility::untargeted(
            TriggerCondition::ControlledPermanentEntersFrom(Zone::Exile),
            COUNTERS,
        ),
    ],
    ..CardRules::EMPTY
};
