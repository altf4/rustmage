// Direct typed Oracle/XMage behavior; full printed obligations pinned in paired provenance.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::SelfEnters,
            targets: one(TargetRule::Object(ObjectTarget {
                kinds: PERMANENT_KINDS,
                nonland: true,
                max_mana: 3,
                ..ObjectTarget::YOUR_GRAVEYARD
            })),
            program: &[Instruction::return_targets(ReturnSpec::OWNER)],
        },
        TriggeredAbility {
            condition: TriggerCondition::AtStep {
                step: TriggerStep::End,
                relation: CastRelation::You,
                guard: StepGuard::Expression {
                    value: StatValue::CardLeftGraveyardThisTurn,
                    minimum: Some(1),
                    maximum: None,
                },
            },
            targets: TargetPlan::NONE,
            program: &[Instruction::draw(1)],
        },
    ],
    ..CardRules::EMPTY
};
