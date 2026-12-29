// Directly authored from the paired complete Oracle and pinned XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::SelfEnters,
            targets: TargetPlan::NONE,
            program: &[Instruction::SearchDifferentNames(SearchSpec {
                filter: SearchFilter::Land,
                maximum: 5,
                destination: SearchDestination::LinkedExile,
                tapped: false,
                reveal: false,
            })],
        },
        TriggeredAbility {
            condition: TriggerCondition::YOUR_END_STEP,
            targets: TargetPlan::NONE,
            program: &[Instruction::RandomLinkedExileToBattlefield],
        },
    ],
    ..CardRules::EMPTY
};
