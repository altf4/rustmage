// Direct typed behavior from Oracle and pinned XMage sources; admission awaits tests.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 4),
    keywords: Keywords::FLYING.union(Keywords::FLASH),
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::SelfEnters,
            targets: TargetPlan::up_to(usize::MAX, TargetRule::OTHER_NONLAND_PERMANENT_YOU_CONTROL),
            program: &[Instruction::AirbendTargets],
        },
        TriggeredAbility {
            condition: TriggerCondition::CastFromExile(&TriggerCondition::SpellCast {
                relation: CastRelation::You,
                filter: CastFilter::Any,
                ordinal: None,
            }),
            targets: TargetPlan::NONE,
            program: &[Instruction::create_tokens(Card(5272), 1)],
        },
    ],
    ..CardRules::EMPTY
};
