pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    extras: &CardExtras {
        transforming_double_face: true,
        ..CardExtras::EMPTY
    },
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::AtStep {
            step: TriggerStep::Upkeep,
            relation: CastRelation::You,
            guard: StepGuard::Always,
        },
        targets: TargetPlan::NONE,
        program: &[
            Instruction::LookAtLibraryTops(PlayerSet::Controller),
            Instruction::may_if(OptionalCondition::LibraryNotEmpty, 1),
            Instruction::RevealTopTransformSourceIf(LibrarySelectionFilter::Kinds(4 | 8)),
        ],
    }],
    ..CardRules::EMPTY
};
