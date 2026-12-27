pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfTargeted {
            relation: CastRelation::Any,
            spells_only: false,
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::ReturnSourceToHand(TargetZone::Battlefield)],
    }],
    extras: &CardExtras {
        cost_alternatives: &[ManaCost {
            generic: 3,
            colored: [0, 0, 0, 1, 0, 0],
        }],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
