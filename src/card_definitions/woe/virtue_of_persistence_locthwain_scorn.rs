// Direct typed behavior from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::AtStep {
            step: TriggerStep::Upkeep,
            relation: CastRelation::You,
            guard: StepGuard::Always,
        },
        targets: one(TargetRule::graveyard(1, TargetRelation::Any)),
        program: &[Instruction::ReturnTargets(ReturnSpec::YOUR_CONTROL)],
    }],
    extras: &CardExtras {
        adventure_spell: Some(Card(5566)),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
