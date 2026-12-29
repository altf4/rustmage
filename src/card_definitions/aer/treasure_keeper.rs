pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfDies,
        targets: TargetPlan::NONE,
        program: &[
            Instruction::RevealLibraryUntilMayCastFree(LibrarySelectionFilter::AllOf(&[
                LibrarySelectionFilter::ExcludingKinds(LAND_KIND),
                LibrarySelectionFilter::ManaValueAtMost(3),
            ])),
            Instruction::BottomLookedLibraryRandom,
        ],
    }],
    ..CardRules::EMPTY
};
