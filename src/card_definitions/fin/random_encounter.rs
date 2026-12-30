// Directly authored from the paired Oracle and pinned XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::ShuffleYourLibrary,
            Instruction::mill(PlayerSet::Controller, 4),
            Instruction::SelectMilled(MilledSelectionSpec {
                filter: MilledFilter::Kinds(CREATURE_KIND),
                count: MilledCount::All,
                destination: MilledDestination::BattlefieldWithHasteAndReturn { ability: 0 },
            }),
        ],
    ),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::Reflexive,
        &[Instruction::ReturnDelayedBattlefieldObjectsToHand],
    )],
    extras: &CardExtras {
        flashback_cost: Some(ManaCost::with_symbols(6, &[ChoiceColor::Red; 2])),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
