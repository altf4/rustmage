// Direct typed behavior from the full pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SpellCast {
            relation: CastRelation::You,
            filter: CastFilter::Colors {
                filter: &CastFilter::Any,
                mask: 31,
            },
            ordinal: None,
        },
        targets: TargetPlan::NONE,
        program: &[
            Instruction::MayOncePerTurn { skip: 2 },
            Instruction::RecordOncePerTurn,
            Instruction::GainLife(PlayerSet::Controller, AmountValue::SpellColors),
        ],
    }],
    activated: &[ActivatedAbility::TAP_ANY_COLOR],
    ..CardRules::EMPTY
};
