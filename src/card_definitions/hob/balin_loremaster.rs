// Oracle uses actual completed discards, rather than XMage's initial hand size.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::Storied],
    }],
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::enters_you(EntryPredicate::SourceOr(
            &EntryPredicate::subtypes(&["Dwarf"]),
        )),
        targets: TargetPlan::NONE,
        program: &[
            Instruction::May { skip: 4 },
            Instruction::DiscardHandRememberCount(PlayerSet::Controller),
            Instruction::Draw(PlayerSet::Controller, AmountValue::MovedCount),
            Instruction::If {
                guard: StepGuard::Expression {
                    value: StatValue::HasEnduringStory,
                    minimum: Some(1),
                    maximum: None,
                },
                skip: 1,
            },
            Instruction::DamagePlayers(PlayerSet::Opponent, AmountValue::MovedCount),
        ],
    }],
    ..CardRules::EMPTY
};
