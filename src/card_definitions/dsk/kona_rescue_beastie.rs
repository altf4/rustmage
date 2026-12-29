// Directly authored from the paired Oracle and pinned XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 3),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SURVIVAL,
        targets: TargetPlan::NONE,
        program: &[Instruction::PutHandFiltered {
            filter: SearchFilter::Kinds(PERMANENT_KINDS),
            skip: 0,
        }],
    }],
    ..CardRules::EMPTY
};
