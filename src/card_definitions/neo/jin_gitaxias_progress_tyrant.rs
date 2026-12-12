const QUALIFY: CastFilter = CastFilter::AnyOf(&[CastFilter::Artifact, CastFilter::InstantSorcery]);

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 5),
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::OncePerTurn(&TriggerCondition::SpellCast {
                relation: CastRelation::You,
                filter: QUALIFY,
                ordinal: None,
            }),
            targets: TargetPlan::NONE,
            program: &[Instruction::CopyCapturedSpell {
                count: SpellCopyCount::One,
                retarget: true,
            }],
        },
        TriggeredAbility {
            condition: TriggerCondition::OncePerTurn(&TriggerCondition::SpellCast {
                relation: CastRelation::Opponent,
                filter: QUALIFY,
                ordinal: None,
            }),
            targets: TargetPlan::NONE,
            program: &[Instruction::CounterRelated],
        },
    ],
    ..CardRules::EMPTY
};
