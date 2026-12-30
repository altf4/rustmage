// Oracle uses actual completed discards, rather than XMage's initial hand size.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::Storied],
    }],
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::enters_you(EntryPredicate::SourceOr(&EntryPredicate::subtypes(&[
            "Dwarf",
        ]))),
        &[
            Instruction::may(4),
            Instruction::Discard {
                players: PlayerSet::Controller,
                amount: DiscardAmount::Hand,
                remember: Some(DiscardResult::Count),
            },
            Instruction::Draw(PlayerSet::Controller, AmountValue::MovedCount),
            Instruction::If {
                guard: StepGuard::at_least(StatValue::HasEnduringStory, 1),
                skip: 1,
            },
            Instruction::DamagePlayers(PlayerSet::Opponent, AmountValue::MovedCount),
        ],
    )],
    ..CardRules::EMPTY
};
