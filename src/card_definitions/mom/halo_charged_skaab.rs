pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::NONE,
        program: &[
            Instruction::Mill(PlayerSet::Each, MillAmount::Fixed(2)),
            Instruction::CollectGraveyard,
            Instruction::SelectMilled(MilledSelectionSpec {
                filter: MilledFilter::WideKinds(4 | 8 | 256),
                count: MilledCount::Range {
                    minimum: 0,
                    maximum: 1,
                },
                destination: MilledDestination::LibraryTop,
            }),
        ],
    }],
    ..CardRules::EMPTY
};
